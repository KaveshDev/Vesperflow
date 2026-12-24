use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use metrolist_db::MusicDatabase;
use metrolist_db::backup::{apply_pending_restore, export_backup, stage_restore_archive};
use metrolist_db::dao_cache::{
    due_pending_scrobbles, insert_recognition_history, upsert_pending_scrobble,
};
use metrolist_db::dao_history::record_history_play;
use metrolist_db::dao_playlist::playlists;
use metrolist_db::dao_song::{
    lyrics_by_id, upsert_album, upsert_artist, upsert_format, upsert_lyrics, upsert_song,
    upsert_song_artist_map,
};
use metrolist_db::models::{
    AlbumEntity, ArtistEntity, FormatEntity, LyricsEntity, PendingScrobble, RecognitionHistory,
    Song, SongArtistMap, SongEntity, now_epoch_ms,
};
use metrolist_innertube::extractor::StreamResolver;
use metrolist_innertube::models::{
    AudioQuality, BrowsePageData, Chip, ContentHints, HomePageData, HomeSection,
    MUSIC_VIDEO_TYPE_ATV, MUSIC_VIDEO_TYPE_OMV, SearchFilter, SearchSummaryPage, SongItem,
    StreamTransport, YTItem, YouTubeLocale,
};
use metrolist_innertube::{
    BotGuardJsRuntime, InnerTubeClient, PAGE_BOUND_TOKEN_ORIGIN_URL, PAGE_BOUND_TOKEN_SCRIPT,
    PAGE_BOUND_USER_AGENT, PageBoundPoTokenProvider, PoTokenProvider, YouTubeRepository,
};
use metrolist_integrations::logging::{
    AppLogWriter, FileCrashStore, LatestRelease, SessionSentinel, UpdateChecker,
};
use metrolist_integrations::scrobble::{
    DrainSummary, LastFmClient, ListenBrainzClient, ScrobbleTrackParams, flush_pending_scrobbles,
};
use metrolist_lyrics::models::LyricsTimingKind;
use metrolist_lyrics::parser::{MlxParser, lrc_offset_ms, lyrics_timing_kind};
use metrolist_lyrics::providers::{LyricsClient, LyricsRequest};
use metrolist_lyrics::romanizer::LyricsRomanizer;
use metrolist_lyrics::translator::LyricsTranslationClient;
use metrolist_media::dsp::{EqualizerConfiguration, EqualizerPreset, EqualizerProfile};
use metrolist_media::player::{MediaInput, MusicPlayer, TrackLoadSpec, capture_pcm16_16khz};
use metrolist_media::shazam::{RecognitionResult, ShazamRecognitionClient};
use metrolist_media::sponsorblock::SponsorBlockClient;
use metrolist_settings::keys::{
    APP_LANGUAGE, AUDIO_BOOST_DB, DEVTOOLS_PLAYBACK_CLIENT, EQUALIZER_CURRENT_PROFILE_JSON,
    EQUALIZER_ENABLED, FAVORITE_SEEDS_JSON, LISTEN_BRAINZ_API_URL, PREFER_WORD_SYNCED_LYRICS,
    PREFERRED_GENRES,
};
use metrolist_settings::{
    AppPaths, Localizer, LyricsProvider, MusicVideoQuality, PlaylistSortType, SettingsStore,
};
use metrolist_win::smtc::{SmtcMetadataUpdate, SmtcPlaybackUpdate};

use crate::cache::{DownloadManager, DownloadStatus, ImageCacheManager, SongCacheManager};
use crate::error::Result;
use crate::filter::{
    ContentFilterConfig, filter_browse_page, filter_home_sections, filter_search_summary,
    is_item_blocked,
};
use crate::palette::extract_seed_color_from_image_bytes;
use crate::queue::{MusicQueue, SleepTimer};

pub type CacheDownloadSpec = (String, Vec<(String, String)>, String);

#[derive(Debug, Clone)]
pub struct ResolvedStreamSource {
    pub spec: TrackLoadSpec,
    pub video_url: Option<String>,
    pub mime_type: Option<String>,
    pub cache_download_url: Option<CacheDownloadSpec>,
    pub client_id: Option<String>,
}

/// Core shared application engine orchestrating DB, YouTube Music, pure-Rust audio, lyrics, caching, and sync.
pub struct AppController {
    pub paths: AppPaths,
    pub settings: SettingsStore,
    pub localizer: Arc<Mutex<Localizer>>,
    pub db: Arc<MusicDatabase>,
    pub http: reqwest::Client,
    pub youtube: Arc<YouTubeRepository>,
    pub lyrics_client: LyricsClient,
    pub translator: LyricsTranslationClient,
    pub player: Arc<MusicPlayer>,
    pub song_cache: SongCacheManager,
    pub image_cache: ImageCacheManager,
    pub downloads: DownloadManager,
    pub queue: Arc<Mutex<MusicQueue>>,
    pub sleep_timer: Arc<Mutex<SleepTimer>>,
    pub sponsorblock: SponsorBlockClient,
    pub shazam: ShazamRecognitionClient,
    pub log_writer: Arc<AppLogWriter>,
    pub crash_store: Arc<FileCrashStore>,
    pub sentinel: SessionSentinel,
    pub was_unclean_shutdown: bool,
}

impl AppController {
    pub fn initialize(paths: AppPaths) -> Result<Self> {
        paths.ensure_dirs()?;
        let mut settings = SettingsStore::open(paths.clone())?;
        let db_path = paths.database_file();
        let pending_dir = paths.pending_restore_dir();
        if let Err(err) = apply_pending_restore(&pending_dir, &db_path, &mut settings) {
            tracing::warn!("Pending backup restore rolled back: {err}");
        }

        let db = Arc::new(MusicDatabase::open(&db_path)?);
        let mut localizer = Localizer::discover_default();
        let configured_lang = settings.get_string(APP_LANGUAGE, "SYSTEM");
        localizer.set_configured_language(&configured_lang);

        let locale =
            YouTubeLocale::resolve(&settings.content_country(), &settings.content_language());
        let innertube = InnerTubeClient::new(locale)?;
        let http = innertube.http().clone();
        let po_tokens: Option<Arc<dyn PoTokenProvider>> = if metrolist_win::webview2_available() {
            let host = Arc::new(metrolist_win::BotGuardWebViewHost::new(
                paths.cache_dir.join("botguard-webview"),
                PAGE_BOUND_TOKEN_ORIGIN_URL,
                PAGE_BOUND_USER_AGENT,
                PAGE_BOUND_TOKEN_SCRIPT,
            ));
            let runtime: Arc<dyn BotGuardJsRuntime> = Arc::new(WinBotGuardRuntime(host));
            match PageBoundPoTokenProvider::new(runtime) {
                Ok(provider) => Some(Arc::new(provider)),
                Err(err) => {
                    tracing::warn!("Failed to initialize BotGuard WebPO provider: {err}");
                    None
                }
            }
        } else {
            None
        };
        let resolver = StreamResolver::new(innertube.clone(), po_tokens);
        let youtube = Arc::new(YouTubeRepository::new(
            innertube.clone(),
            resolver,
            Some(Arc::clone(&db)),
        ));
        let lyrics_client = LyricsClient::new(http.clone(), Some(innertube));
        let translator = LyricsTranslationClient::new(http.clone());
        let player = Arc::new(MusicPlayer::new());

        let song_cache = SongCacheManager::new(Arc::clone(&db), paths.audio_cache_dir())?;
        let image_cache = ImageCacheManager::new(paths.image_cache_dir(), http.clone(), 48)?;
        let downloads = DownloadManager::new(Arc::clone(&db), paths.downloads_dir(), 3)?;

        let queue_file = paths.state_dir.join("persisted_queue.json");
        let restored_queue = MusicQueue::load_from_file(&queue_file)
            .map(|(q, _pos)| q)
            .unwrap_or_default();

        let log_writer = Arc::new(AppLogWriter::new(
            paths.logs_dir().join("app.log"),
            2 * 1024 * 1024,
            3,
        ));
        let crash_store = Arc::new(FileCrashStore::new(paths.state_dir.join("crashes")));
        let sentinel = SessionSentinel::new(paths.logs_dir());
        let was_unclean_shutdown = sentinel.mark_started().unwrap_or(false);

        let controller = Self {
            paths,
            settings,
            localizer: Arc::new(Mutex::new(localizer)),
            db,
            http,
            youtube,
            lyrics_client,
            translator,
            player,
            song_cache,
            image_cache,
            downloads,
            queue: Arc::new(Mutex::new(restored_queue)),
            sleep_timer: Arc::new(Mutex::new(SleepTimer::default())),
            sponsorblock: SponsorBlockClient::new(),
            shazam: ShazamRecognitionClient::new(),
            log_writer,
            crash_store,
            sentinel,
            was_unclean_shutdown,
        };

        controller.sync_settings_to_innertube_and_player();
        Ok(controller)
    }

    pub fn sync_settings_to_innertube_and_player(&self) {
        let cookie = self.settings.inner_tube_cookie();
        let visitor = self.settings.visitor_data();
        let data_sync = self.settings.data_sync_id();
        let auth_user = self.settings.inner_tube_auth_user();
        let use_login = self.settings.get_bool("useLoginForBrowse", true);

        let locale = YouTubeLocale::resolve(
            &self.settings.content_country(),
            &self.settings.content_language(),
        );
        let client = self.youtube.inner_tube();
        client.set_locale(locale);
        let _ = client.replace_session(
            (!cookie.is_empty()).then_some(cookie.as_str()),
            (!visitor.is_empty()).then_some(visitor.as_str()),
            (!data_sync.is_empty()).then_some(data_sync.as_str()),
            &auth_user,
            use_login,
            None,
        );

        let app_lang = self.settings.app_language();
        if let Ok(mut loc) = self.localizer.lock() {
            loc.set_configured_language(&app_lang);
        }

        self.player.set_volume(self.settings.volume());
        self.player.set_tempo(
            self.settings.playback_speed(),
            self.settings.playback_pitch(),
        );
        self.player.set_loudness_normalization(
            self.settings.audio_normalization(),
            self.settings.loudness_level(),
        );
        self.player.set_skip_silence(
            self.settings.skip_silence(),
            self.settings.skip_silence_instant(),
        );

        let eq_enabled = self.settings.get_bool(EQUALIZER_ENABLED, false);
        let preamp_db = f64::from(self.settings.get_f32(AUDIO_BOOST_DB, 0.0));
        let profile = if eq_enabled {
            let prof_json = self.settings.get_string(EQUALIZER_CURRENT_PROFILE_JSON, "");
            Some(
                serde_json::from_str::<EqualizerProfile>(&prof_json)
                    .unwrap_or_else(|_| EqualizerPreset::Flat.to_profile()),
            )
        } else {
            None
        };
        self.player
            .set_equalizer(EqualizerConfiguration { profile, preamp_db });
        let out_dev = self
            .settings
            .get_string(metrolist_settings::keys::AUDIO_OUTPUT_DEVICE, "");
        if !out_dev.trim().is_empty() {
            self.player.set_output_device(Some(out_dev));
        }
    }

    pub fn content_filter_config(&self) -> ContentFilterConfig {
        ContentFilterConfig::from_settings(&self.settings)
    }

    pub fn set_locale(&self, country: &str, language: &str) {
        let locale = YouTubeLocale::resolve(country, language);
        self.youtube.inner_tube().set_locale(locale);
    }

    pub fn user_playlist_ids(&self) -> HashSet<String> {
        let mut ids = HashSet::new();
        if let Ok(list) = self
            .db
            .with_conn(|c| playlists(c, PlaylistSortType::CREATE_DATE, false))
        {
            for p in list {
                let raw = p.playlist.browse_id.as_deref().unwrap_or(&p.playlist.id);
                let norm = raw.strip_prefix("VL").unwrap_or(raw).to_string();
                if !norm.is_empty() {
                    ids.insert(norm);
                }
            }
        }
        ids
    }

    /// Loads Home discovery feed, excluding `FEmusic_library*` / `MPLA*` / blocked items,
    /// building tailored shelves & vibe chips from onboarding preferences when set (with
    /// `__discover_all__` opt-in for unfiltered YouTube Home), and caching offline snapshot.
    pub async fn load_home(
        &self,
        continuation: Option<&str>,
        params: Option<&str>,
    ) -> Result<HomePageData> {
        let cfg = self.content_filter_config();
        let user_pls = self.user_playlist_ids();
        let signed_in = !self.settings.inner_tube_cookie().trim().is_empty();

        let discover_all = params == Some("__discover_all__");
        let vibe_param = params.and_then(|p| p.strip_prefix("__vibe__:"));
        let yt_params = if discover_all || vibe_param.is_some() {
            None
        } else {
            params
        };

        let genres_raw = self.settings.get_string(PREFERRED_GENRES, "");
        let seeds_raw = self.settings.get_string(FAVORITE_SEEDS_JSON, "");
        let genres: Vec<String> = genres_raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        let seeds: Vec<serde_json::Value> = serde_json::from_str(&seeds_raw).unwrap_or_default();
        let has_prefs = !genres.is_empty() || !seeds.is_empty();

        let wants_tailored =
            continuation.is_none() && (vibe_param.is_some() || (params.is_none() && has_prefs));

        let home_fut = async {
            if wants_tailored && vibe_param.is_some() {
                Ok(HomePageData::default())
            } else {
                self.youtube.home(continuation, yt_params).await
            }
        };
        let tailored_fut = async {
            if !wants_tailored {
                return Vec::new();
            }
            tokio::time::timeout(
                Duration::from_secs(6),
                self.build_tailored_home_sections(&genres, &seeds, vibe_param),
            )
            .await
            .unwrap_or_default()
        };

        let (home_res, tailored_sections) = tokio::join!(home_fut, tailored_fut);

        match home_res {
            Ok(mut page) => {
                let hide_raw_untailored = continuation.is_none()
                    && !discover_all
                    && has_prefs
                    && !tailored_sections.is_empty();

                if hide_raw_untailored {
                    page.sections = tailored_sections;
                    page.continuation = None;
                } else if !tailored_sections.is_empty() {
                    let mut combined = tailored_sections;
                    combined.extend(page.sections);
                    page.sections = combined;
                }

                page.sections = filter_home_sections(page.sections, &cfg, &user_pls, signed_in);

                if continuation.is_none() {
                    if has_prefs || discover_all || vibe_param.is_some() {
                        page.chips = build_personalized_chips(&genres, &page.chips);
                    }
                    if cfg.hide_podcasts {
                        page.chips.retain(|c| {
                            let low = c.title.trim().to_ascii_lowercase();
                            !low.contains("podcast") && low != "episodes"
                        });
                    }
                }

                if continuation.is_none()
                    && params.is_none()
                    && let Ok(serialized) = serde_json::to_string(&page)
                {
                    self.settings.set_string("lastHomePageJson", serialized);
                    let _ = self.settings.flush();
                }
                Ok(page)
            }
            Err(err) => {
                if !tailored_sections.is_empty() {
                    let sections =
                        filter_home_sections(tailored_sections, &cfg, &user_pls, signed_in);
                    if !sections.is_empty() {
                        return Ok(HomePageData {
                            chips: build_personalized_chips(&genres, &[]),
                            sections,
                            continuation: None,
                        });
                    }
                }
                if continuation.is_none() && params.is_none() {
                    let cached = self.settings.get_string("lastHomePageJson", "");
                    if !cached.is_empty()
                        && let Ok(mut page) = serde_json::from_str::<HomePageData>(&cached)
                    {
                        page.sections =
                            filter_home_sections(page.sections, &cfg, &user_pls, signed_in);
                        if has_prefs {
                            page.chips = build_personalized_chips(&genres, &page.chips);
                        }
                        return Ok(page);
                    }
                }
                Err(err.into())
            }
        }
    }

    async fn fetch_seed_recommendations(
        &self,
        seed: &serde_json::Value,
        exclude_seed: bool,
    ) -> (String, Vec<YTItem>) {
        let (id, title, kind) = if let Some(s) = seed.as_str() {
            ("", s.trim().to_string(), "")
        } else {
            let id = seed.get("id").and_then(|v| v.as_str()).unwrap_or("").trim();
            let title = seed
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let kind = seed.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            (id, title, kind)
        };
        let is_artist = kind == "artist" || id.starts_with("UC");

        let mut items = Vec::new();
        let mut seen = HashSet::new();

        if !is_artist
            && !id.is_empty()
            && let Ok((songs, _)) = self
                .youtube
                .next_up(Some(id), Some(&format!("RDAMVM{id}")), None, None)
                .await
        {
            for s in songs {
                if exclude_seed && s.id == id {
                    continue;
                }
                if seen.insert(s.id.clone()) {
                    items.push(YTItem::Song(s));
                }
                if items.len() >= 12 {
                    break;
                }
            }
        }

        if is_artist
            && !id.is_empty()
            && let Ok((_, _, page)) = self.youtube.artist(id).await
        {
            for item in page.sections.into_iter().flat_map(|s| s.items) {
                if matches!(item, YTItem::Song(_)) && seen.insert(item.id().to_string()) {
                    items.push(item);
                    if items.len() >= 12 {
                        break;
                    }
                }
            }
        }

        if items.is_empty()
            && !title.is_empty()
            && let Ok(page) = self
                .youtube
                .search_filtered(&title, SearchFilter::Song)
                .await
        {
            for item in page.sections.into_iter().flat_map(|s| s.items).take(12) {
                if exclude_seed && !id.is_empty() && item.id() == id {
                    continue;
                }
                if seen.insert(item.id().to_string()) {
                    items.push(item);
                }
            }
        }

        (title, items)
    }

    async fn build_tailored_home_sections(
        &self,
        genres: &[String],
        seeds: &[serde_json::Value],
        vibe_filter: Option<&str>,
    ) -> Vec<HomeSection> {
        let mut sections = Vec::new();

        if let Some(vibe) = vibe_filter {
            let q_mix = format!("{vibe} music");
            let q_hits = format!("{vibe} hits");
            let (mix_res, hits_res, pl_res) = tokio::join!(
                self.youtube.search_filtered(&q_mix, SearchFilter::Song),
                self.youtube.search_filtered(&q_hits, SearchFilter::Song),
                self.youtube
                    .search_filtered(vibe, SearchFilter::CommunityPlaylist),
            );
            let mut seen = HashSet::new();
            if let Ok(page) = mix_res {
                let items: Vec<YTItem> = page
                    .sections
                    .into_iter()
                    .flat_map(|s| s.items)
                    .filter(|i| seen.insert(i.id().to_string()))
                    .take(16)
                    .collect();
                if !items.is_empty() {
                    sections.push(HomeSection {
                        title: format!("{vibe} Mix"),
                        browse_id: None,
                        params: None,
                        items,
                    });
                }
            }
            if let Ok(page) = hits_res {
                let items: Vec<YTItem> = page
                    .sections
                    .into_iter()
                    .flat_map(|s| s.items)
                    .filter(|i| seen.insert(i.id().to_string()))
                    .take(14)
                    .collect();
                if !items.is_empty() {
                    sections.push(HomeSection {
                        title: format!("{vibe} Essentials"),
                        browse_id: None,
                        params: None,
                        items,
                    });
                }
            }
            if let Ok(page) = pl_res {
                let items: Vec<YTItem> = page
                    .sections
                    .into_iter()
                    .flat_map(|s| s.items)
                    .filter(|i| seen.insert(i.id().to_string()))
                    .take(10)
                    .collect();
                if !items.is_empty() {
                    sections.push(HomeSection {
                        title: format!("{vibe} Playlists"),
                        browse_id: None,
                        params: None,
                        items,
                    });
                }
            }
            return sections;
        }

        // Default tailored Home: fetch seed recommendations & genre mixes concurrently.
        let seed0 = seeds.first();
        let seed1 = seeds.get(1);
        let seed2 = seeds.get(2);
        let genre0 = genres.first().map(String::as_str);
        let genre1 = genres.get(1).map(String::as_str);
        let genre2 = genres.get(2).map(String::as_str);

        let seed0_fut = async {
            match seed0 {
                Some(s) => Some(self.fetch_seed_recommendations(s, false).await),
                None => None,
            }
        };
        let seed1_fut = async {
            match seed1 {
                Some(s) => Some(self.fetch_seed_recommendations(s, false).await),
                None => None,
            }
        };
        let seed2_fut = async {
            match seed2 {
                Some(s) => Some(self.fetch_seed_recommendations(s, false).await),
                None => None,
            }
        };
        let g0_fut = async {
            match genre0 {
                Some(g) => Some((
                    g.to_string(),
                    self.youtube
                        .search_filtered(&format!("{g} music"), SearchFilter::Song)
                        .await,
                )),
                None => None,
            }
        };
        let g1_fut = async {
            match genre1 {
                Some(g) => Some((
                    g.to_string(),
                    self.youtube
                        .search_filtered(&format!("{g} music"), SearchFilter::Song)
                        .await,
                )),
                None => None,
            }
        };
        let g2_fut = async {
            match genre2 {
                Some(g) => Some((
                    g.to_string(),
                    self.youtube
                        .search_filtered(&format!("{g} hits"), SearchFilter::Song)
                        .await,
                )),
                None => None,
            }
        };

        let (r_seed0, r_seed1, r_seed2, r_g0, r_g1, r_g2) =
            tokio::join!(seed0_fut, seed1_fut, seed2_fut, g0_fut, g1_fut, g2_fut);

        // 1. Quick Picks For You (blended across seeds + genres)
        let mut quick_picks = Vec::new();
        let mut quick_seen = HashSet::new();
        let mut genre_results: Vec<(String, Vec<YTItem>)> = Vec::new();
        for g_opt in [r_g0, r_g1, r_g2].into_iter().flatten() {
            if let Ok(page) = g_opt.1 {
                let items: Vec<YTItem> = page.sections.into_iter().flat_map(|s| s.items).collect();
                if !items.is_empty() {
                    genre_results.push((g_opt.0, items));
                }
            }
        }
        let seed_results: Vec<(String, Vec<YTItem>)> = [r_seed0, r_seed1, r_seed2]
            .into_iter()
            .flatten()
            .filter(|(_, items)| !items.is_empty())
            .collect();

        for (_, items) in &seed_results {
            for item in items.iter().take(5) {
                if quick_seen.insert(item.id().to_string()) {
                    quick_picks.push(item.clone());
                }
            }
        }
        for (_, items) in &genre_results {
            for item in items.iter().take(4) {
                if quick_seen.insert(item.id().to_string()) {
                    quick_picks.push(item.clone());
                }
            }
        }
        if !quick_picks.is_empty() {
            sections.push(HomeSection {
                title: "Quick Picks For You".to_string(),
                browse_id: None,
                params: None,
                items: quick_picks,
            });
        }

        // 2. "Because you like <Seed>" shelves
        for (title, items) in seed_results {
            if title.is_empty() || items.is_empty() {
                continue;
            }
            sections.push(HomeSection {
                title: format!("Because you like {title}"),
                browse_id: None,
                params: None,
                items,
            });
        }

        // 3. "<Genre> Mix" shelves
        for (genre, items) in genre_results {
            let deduped: Vec<YTItem> = items.into_iter().take(14).collect();
            if !deduped.is_empty() {
                sections.push(HomeSection {
                    title: format!("{genre} Mix"),
                    browse_id: None,
                    params: None,
                    items: deduped,
                });
            }
        }

        sections
    }

    /// Builds YouTube Music Radio (`RDAMVM{videoId}`) recommendations blended with user
    /// personalization seeds / genres without mutating the queue directly.
    pub async fn build_radio_recommendations(
        &self,
        song: &SongItem,
    ) -> (Vec<SongItem>, Option<String>) {
        let radio_pid = format!("RDAMVM{}", song.id);
        let (mut songs, mut cont) = self
            .youtube
            .next_up(Some(&song.id), Some(&radio_pid), None, None)
            .await
            .unwrap_or_default();

        if songs.len() <= 1
            && let Ok((alt_songs, alt_cont)) =
                self.youtube.next_up(Some(&song.id), None, None, None).await
            && alt_songs.len() > songs.len()
        {
            songs = alt_songs;
            cont = alt_cont;
        }

        let cfg = self.content_filter_config();
        let mut seen = HashSet::new();
        seen.insert(song.id.clone());
        let mut filtered: Vec<SongItem> = Vec::new();
        for s in songs {
            if s.is_unavailable || (cfg.hide_podcasts && s.is_podcast()) {
                continue;
            }
            if is_item_blocked(&YTItem::Song(s.clone()), &cfg) {
                continue;
            }
            if seen.insert(s.id.clone()) {
                filtered.push(s);
            }
        }

        // Only fall back to personalization seeds / genres when YouTube Music RDAMVM
        // returned too few vibe-matched songs (< 5). This ensures playing Phonk queues
        // pure Phonk instead of mixing in unrelated saved seeds or genres.
        let seeds_raw = self.settings.get_string(FAVORITE_SEEDS_JSON, "");
        let genres_raw = self.settings.get_string(PREFERRED_GENRES, "");
        let seeds: Vec<serde_json::Value> = serde_json::from_str(&seeds_raw).unwrap_or_default();
        let genres: Vec<String> = genres_raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();

        if (!seeds.is_empty() || !genres.is_empty()) && filtered.len() < 5 {
            let seed_pick = seeds.first().cloned();
            let genre_pick = genres.first().cloned();
            let extra_fut = async {
                let mut extras: Vec<SongItem> = Vec::new();
                if let Some(ref seed_val) = seed_pick {
                    let (_, items) = self.fetch_seed_recommendations(seed_val, true).await;
                    for it in items {
                        if let YTItem::Song(s) = it {
                            extras.push(s);
                        }
                    }
                }
                if extras.is_empty()
                    && let Some(g) = genre_pick
                    && let Ok(page) = self
                        .youtube
                        .search_filtered(&format!("{g} music"), SearchFilter::Song)
                        .await
                {
                    for sec in page.sections {
                        for it in sec.items {
                            if let YTItem::Song(s) = it {
                                extras.push(s);
                            }
                        }
                    }
                }
                extras
            };
            if let Ok(extras) = tokio::time::timeout(Duration::from_secs(3), extra_fut).await {
                let mut added_personal = 0usize;
                for s in extras {
                    if added_personal >= 6 {
                        break;
                    }
                    if s.is_unavailable
                        || (cfg.hide_podcasts && s.is_podcast())
                        || is_item_blocked(&YTItem::Song(s.clone()), &cfg)
                    {
                        continue;
                    }
                    if seen.insert(s.id.clone()) {
                        filtered.push(s);
                        added_personal += 1;
                    }
                }
            }
        }

        (filtered, cont)
    }

    /// Starts YouTube Music Radio (`RDAMVM{videoId}`) for the given song and appends
    /// mood-matched recommendations plus user personalization seed tracks to the active queue.
    pub async fn start_radio_for_song(&self, song: &SongItem) -> Result<usize> {
        let radio_pid = format!("RDAMVM{}", song.id);
        let (filtered, cont) = self.build_radio_recommendations(song).await;
        let added = filtered.len();
        {
            let mut q = self.queue.lock().expect("queue lock");
            if q.current().map(|e| e.song.id.as_str()) != Some(song.id.as_str()) {
                return Ok(0);
            }
            q.playlist_id = Some(radio_pid);
            q.append_recommendations(filtered, cont);
        }
        let _ = self.save_queue();
        Ok(added)
    }

    /// Searches `Songs` and `Videos` concurrently, boosting Official Music Videos (`OMV`)
    /// into song results while filtering non-music noise (news, debates, podcasts, episodes).
    pub async fn search_songs_with_omv(&self, query: &str) -> Result<BrowsePageData> {
        let cfg = self.content_filter_config();
        let (song_res, video_res) = tokio::join!(
            self.youtube.search_filtered(query, SearchFilter::Song),
            self.youtube.search_filtered(query, SearchFilter::Video),
        );
        let mut page = song_res?;
        if let Ok(vid_page) = video_res {
            merge_omv_into_song_page(&mut page, vid_page, query, &cfg);
        }
        Ok(filter_browse_page(page, &cfg))
    }

    /// Searches `All` (`search_summary`) and enriches `"Songs"` with Official Music Videos (`OMV`)
    /// so famous tracks indexed as `OMV` appear directly under Songs/All without switching tabs.
    pub async fn search_summary_with_omv(&self, query: &str) -> Result<SearchSummaryPage> {
        let cfg = self.content_filter_config();
        let (summary_res, song_res, video_res) = tokio::join!(
            self.youtube.search_summary(query),
            self.youtube.search_filtered(query, SearchFilter::Song),
            self.youtube.search_filtered(query, SearchFilter::Video),
        );
        let mut summary = summary_res?;
        let mut omv_candidates = Vec::new();
        if let Ok(sp) = song_res {
            for sec in sp.sections {
                for it in sec.items {
                    if let YTItem::Song(s) = it {
                        omv_candidates.push(s);
                    }
                }
            }
        }
        if let Ok(vp) = video_res {
            for sec in vp.sections {
                for it in sec.items {
                    if let YTItem::Song(s) = it
                        && is_music_video_candidate(&s)
                    {
                        omv_candidates.push(s);
                    }
                }
            }
        }
        enrich_summary_songs(&mut summary, omv_candidates, query, &cfg);
        Ok(filter_search_summary(summary, &cfg))
    }

    /// Loads the next page of radio recommendations using the queue's continuation token.
    pub async fn load_radio_continuation(&self) -> Result<usize> {
        let cont = {
            let q = self.queue.lock().expect("queue lock");
            q.continuation.clone()
        };
        let Some(tok) = cont else {
            return Ok(0);
        };
        let (songs, next_cont) = self.youtube.next_up(None, None, None, Some(&tok)).await?;
        let added = songs.len();
        {
            let mut q = self.queue.lock().expect("queue lock");
            q.append_recommendations(songs, next_cont);
        }
        let _ = self.save_queue();
        Ok(added)
    }

    pub async fn resolve_playback_source(
        &self,
        song: &SongItem,
        want_video: bool,
    ) -> Result<ResolvedStreamSource> {
        if (song.is_local || song.id.starts_with("local_"))
            && let Some(path) = song
                .endpoint_params
                .as_deref()
                .filter(|p| Path::new(p).is_file())
        {
            return Ok(ResolvedStreamSource {
                spec: TrackLoadSpec {
                    id: song.id.clone(),
                    input: MediaInput::File(PathBuf::from(path)),
                    loudness_db: None,
                    perceptual_loudness_db: None,
                    duration_ms_hint: song.duration.map(|s| s * 1000),
                    start_position_ms: 0,
                },
                video_url: None,
                mime_type: None,
                cache_download_url: None,
                client_id: None,
            });
        }

        if !want_video && let Some(dl_path) = self.downloads.downloaded_file(&song.id)? {
            return Ok(ResolvedStreamSource {
                spec: TrackLoadSpec {
                    id: song.id.clone(),
                    input: MediaInput::File(dl_path),
                    loudness_db: None,
                    perceptual_loudness_db: None,
                    duration_ms_hint: song.duration.map(|s| s * 1000),
                    start_position_ms: 0,
                },
                video_url: None,
                mime_type: None,
                cache_download_url: None,
                client_id: None,
            });
        }

        if !want_video && let Some(cached) = self.song_cache.lookup(&song.id)? {
            return Ok(ResolvedStreamSource {
                spec: TrackLoadSpec {
                    id: song.id.clone(),
                    input: MediaInput::File(PathBuf::from(&cached.file_path)),
                    loudness_db: None,
                    perceptual_loudness_db: None,
                    duration_ms_hint: song.duration.map(|s| s * 1000),
                    start_position_ms: 0,
                },
                video_url: None,
                mime_type: cached.mime_type,
                cache_download_url: None,
                client_id: None,
            });
        }

        let quality = match self.settings.get_i32("audioQuality", 0) {
            1 => AudioQuality::Low,
            2 => AudioQuality::High,
            _ => AudioQuality::Auto,
        };

        let hints = ContentHints {
            explicit: song.is_explicit,
            kids: false,
            age_restricted: false,
            live: false,
            uploaded: song.is_uploaded,
            want_video,
        };

        let override_client = self.settings.get_string(DEVTOOLS_PLAYBACK_CLIENT, "");
        let extracted = self
            .youtube
            .resolve_stream(
                &song.id,
                hints,
                quality,
                (!override_client.is_empty()).then_some(override_client.as_str()),
            )
            .await?;

        let fmt_entity = FormatEntity {
            id: song.id.clone(),
            itag: extracted.format.itag,
            mime_type: extracted.format.mime_type.clone(),
            codecs: extracted.format.codecs(),
            bitrate: extracted.format.bitrate as i32,
            sample_rate: extracted.format.sample_rate_hz(),
            content_length: extracted.format.content_length_bytes().unwrap_or(0) as i64,
            loudness_db: extracted.loudness_db,
            perceptual_loudness_db: extracted.perceptual_loudness_db,
            playback_url: match &extracted.transport {
                StreamTransport::DirectUrl { url } => Some(url.clone()),
                StreamTransport::Hls { manifest_url } => Some(manifest_url.clone()),
                StreamTransport::Sabr { server_abr_url, .. } => Some(server_abr_url.clone()),
            },
        };
        let _ = self.db.with_conn(|conn| upsert_format(conn, &fmt_entity));

        let headers = metrolist_innertube::stream_headers_for_client(
            &extracted.client_name,
            &extracted.user_agent,
        );

        let ext_hint = if extracted.format.mime_type.contains("webm")
            || extracted.format.mime_type.contains("opus")
        {
            Some("webm".into())
        } else if extracted.format.mime_type.starts_with("video/mp4") {
            Some("mp4".into())
        } else {
            Some("m4a".into())
        };

        let direct_video_url = extracted.video_stream_url.clone();
        let (input, cache_info, video_url) = match extracted.transport {
            StreamTransport::DirectUrl { url } => {
                let cache_data = if self.settings.song_cache_enabled() {
                    Some((
                        url.clone(),
                        headers.clone(),
                        ext_hint.clone().unwrap_or_else(|| "m4a".into()),
                    ))
                } else {
                    None
                };
                let v_url = if want_video {
                    direct_video_url.or_else(|| Some(url.clone()))
                } else {
                    None
                };
                (
                    MediaInput::HttpRange {
                        url,
                        headers,
                        known_size: extracted.format.content_length_bytes(),
                        ext_hint,
                    },
                    cache_data,
                    v_url,
                )
            }
            StreamTransport::Hls { manifest_url } => {
                let v_url = if want_video {
                    direct_video_url.or_else(|| Some(manifest_url.clone()))
                } else {
                    None
                };
                (
                    MediaInput::Hls {
                        url_or_path: manifest_url,
                        headers,
                    },
                    None,
                    v_url,
                )
            }
            StreamTransport::Sabr {
                server_abr_url: _,
                bootstrap,
                prefetched,
            } => {
                let v_url = if want_video { direct_video_url } else { None };
                (
                    MediaInput::Sabr {
                        bootstrap,
                        prefetched,
                        ext_hint,
                    },
                    None,
                    v_url,
                )
            }
        };

        let duration_ms_hint = song
            .duration
            .filter(|&s| s > 0)
            .map(|s| s * 1000)
            .or_else(|| {
                extracted
                    .format
                    .approx_duration_ms
                    .as_deref()
                    .and_then(|s| s.parse::<i64>().ok())
                    .filter(|&d| d > 0)
            })
            .or_else(|| {
                extracted
                    .video_details
                    .as_ref()
                    .and_then(|vd| vd.length_seconds.as_deref())
                    .and_then(|s| s.parse::<i64>().ok())
                    .filter(|&s| s > 0)
                    .map(|s| s * 1000)
            });

        Ok(ResolvedStreamSource {
            spec: TrackLoadSpec {
                id: song.id.clone(),
                input,
                loudness_db: extracted.loudness_db,
                perceptual_loudness_db: extracted.perceptual_loudness_db,
                duration_ms_hint,
                start_position_ms: 0,
            },
            video_url,
            mime_type: Some(extracted.format.mime_type),
            cache_download_url: cache_info,
            client_id: Some(extracted.client_id),
        })
    }

    pub fn mark_stream_client_failed(&self, client_id: &str) {
        self.youtube
            .stream_resolver()
            .health()
            .record_failure(client_id, Some(403));
    }

    pub fn mark_stream_client_po_limited(&self, client_id: &str) {
        self.youtube
            .stream_resolver()
            .health()
            .record_po_limit_failure(client_id);
    }

    pub fn mark_stream_client_succeeded(&self, client_id: &str) {
        self.youtube
            .stream_resolver()
            .health()
            .record_success(client_id);
    }

    pub fn desired_video_max_height(&self) -> i32 {
        MusicVideoQuality::from_ordinal(self.settings.get_i32("musicVideoQuality", 0))
            .unwrap_or(MusicVideoQuality::AUTO)
            .target_height()
            .unwrap_or(1080) as i32
    }

    pub async fn preload_next_song(&self, song: &SongItem) {
        if !self.settings.get_bool("preloadNextTrack", true) {
            return;
        }
        if let Ok(resolved) = self.resolve_playback_source(song, false).await
            && let Some((url, headers, ext)) = resolved.cache_download_url
        {
            let _ = self
                .fetch_and_cache_stream(song, &url, &headers, &ext, resolved.mime_type.as_deref())
                .await;
        }
    }

    async fn download_http_chunked(
        &self,
        url: &str,
        headers: &[(String, String)],
        content_length: Option<u64>,
    ) -> std::result::Result<Vec<u8>, String> {
        const CHUNK: u64 = 1024 * 1024;
        const MAX_BYTES: u64 = 96 * 1024 * 1024;
        let mut out = Vec::new();
        let mut offset = 0u64;
        let mut total = content_length;

        loop {
            if offset >= MAX_BYTES {
                return Err("File exceeds download size limit (96 MB)".to_string());
            }
            let end = match total {
                Some(t) if t > 0 => (offset + CHUNK - 1).min(t - 1),
                _ => offset + CHUNK - 1,
            };
            let range_val = format!("bytes={offset}-{end}");
            let mut last_err = String::new();
            let mut got_chunk: Option<(u16, Option<u64>, Vec<u8>)> = None;

            for _attempt in 0..3 {
                let mut req = self.http.get(url).header("Range", &range_val);
                for (k, v) in headers {
                    if !k.eq_ignore_ascii_case("range") {
                        req = req.header(k, v);
                    }
                }
                match req.send().await {
                    Ok(resp) => {
                        let status = resp.status().as_u16();
                        if status == 416 && !out.is_empty() {
                            return Ok(out);
                        }
                        if !resp.status().is_success() {
                            last_err = format!("Download HTTP {status}");
                            if status == 403 || status == 404 {
                                return Err(last_err);
                            }
                            tokio::time::sleep(Duration::from_millis(250)).await;
                            continue;
                        }
                        let parsed_total = resp
                            .headers()
                            .get(reqwest::header::CONTENT_RANGE)
                            .and_then(|v| v.to_str().ok())
                            .and_then(|s| s.rsplit('/').next())
                            .and_then(|n| n.parse::<u64>().ok());
                        match resp.bytes().await {
                            Ok(b) => {
                                got_chunk = Some((status, parsed_total, b.to_vec()));
                                break;
                            }
                            Err(e) => {
                                last_err =
                                    metrolist_innertube::error::sanitize_error_urls(&e.to_string());
                                tokio::time::sleep(Duration::from_millis(250)).await;
                            }
                        }
                    }
                    Err(e) => {
                        last_err = metrolist_innertube::error::sanitize_error_urls(&e.to_string());
                        tokio::time::sleep(Duration::from_millis(250)).await;
                    }
                }
            }

            let Some((status, parsed_total, chunk)) = got_chunk else {
                return Err(if last_err.is_empty() {
                    "Download failed".to_string()
                } else {
                    last_err
                });
            };
            if let Some(t) = parsed_total {
                total = Some(t);
            }
            if chunk.is_empty() {
                break;
            }
            let chunk_len = chunk.len() as u64;
            out.extend_from_slice(&chunk);
            offset += chunk_len;
            if status == 200 {
                break;
            }
            if let Some(t) = total
                && offset >= t
            {
                break;
            }
            if chunk_len < (end - (offset - chunk_len) + 1) && total.is_none() {
                break;
            }
        }
        if out.is_empty() {
            return Err("Downloaded audio stream was empty".to_string());
        }
        Ok(out)
    }

    pub async fn fetch_and_cache_stream(
        &self,
        song: &SongItem,
        url: &str,
        headers: &[(String, String)],
        ext: &str,
        mime: Option<&str>,
    ) -> Option<PathBuf> {
        let mut req = self.http.get(url);
        for (k, v) in headers {
            req = req.header(k, v);
        }
        let resp = req.send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        let bytes = resp.bytes().await.ok()?;
        if bytes.is_empty() {
            return None;
        }
        self.song_cache
            .store_bytes(song, &bytes, ext, mime, self.settings.max_song_cache_mb())
            .ok()
    }

    pub async fn download_song(&self, song: &SongItem) -> Result<PathBuf> {
        let sem = self.downloads.permits();
        let _permit = sem.acquire().await;
        self.downloads
            .set_status(&song.id, DownloadStatus::Downloading);
        self.upsert_song_item(song)?;

        let resolved = self.resolve_playback_source(song, false).await?;
        let out_path = match resolved.spec.input {
            MediaInput::File(existing) => {
                let bytes = std::fs::read(&existing)?;
                let ext = existing
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("m4a");
                self.downloads.save_downloaded_bytes(
                    song,
                    &bytes,
                    ext,
                    resolved.mime_type.as_deref(),
                )?
            }
            MediaInput::HttpRange {
                url,
                headers,
                ext_hint,
                known_size,
            } => {
                let bytes = match self.download_http_chunked(&url, &headers, known_size).await {
                    Ok(b) => b,
                    Err(e) => {
                        let msg = metrolist_innertube::error::sanitize_error_urls(&e);
                        self.downloads
                            .set_status(&song.id, DownloadStatus::Failed(msg.clone()));
                        return Err(crate::error::CoreError::InvalidInput(msg));
                    }
                };
                let ext = ext_hint.as_deref().unwrap_or("m4a");
                self.downloads.save_downloaded_bytes(
                    song,
                    &bytes,
                    ext,
                    resolved.mime_type.as_deref(),
                )?
            }
            MediaInput::Sabr {
                bootstrap,
                ext_hint,
                ..
            } => {
                let bytes = match metrolist_innertube::sabr::download_sabr_audio(
                    &self.http,
                    &bootstrap,
                    96 * 1024 * 1024,
                )
                .await
                {
                    Ok(b) => b,
                    Err(e) => {
                        let msg = e.to_string();
                        self.downloads
                            .set_status(&song.id, DownloadStatus::Failed(msg.clone()));
                        return Err(crate::error::CoreError::InvalidInput(msg));
                    }
                };
                let ext = ext_hint.as_deref().unwrap_or("webm");
                self.downloads.save_downloaded_bytes(
                    song,
                    &bytes,
                    ext,
                    resolved.mime_type.as_deref(),
                )?
            }
            _ => {
                let msg = "HLS download requires FFmpeg".to_string();
                self.downloads
                    .set_status(&song.id, DownloadStatus::Failed(msg.clone()));
                return Err(crate::error::CoreError::InvalidInput(msg));
            }
        };

        if let Ok(Some(lyr)) = self.fetch_or_load_lyrics(song, false).await {
            let lrc_path = out_path.with_extension("lrc");
            let _ = metrolist_settings::properties::atomic_write_bytes(
                &lrc_path,
                lyr.lyrics.as_bytes(),
                false,
            );
        }
        Ok(out_path)
    }

    pub async fn fetch_or_load_lyrics(
        &self,
        song: &SongItem,
        force_refresh: bool,
    ) -> Result<Option<LyricsEntity>> {
        if !force_refresh
            && let Some(cached) = self.db.with_conn(|c| lyrics_by_id(c, &song.id))?
            && cached.lyrics != LyricsEntity::LYRICS_NOT_FOUND
        {
            return Ok(Some(cached));
        }

        let artist_str = song
            .artists
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let order_str = self.settings.get_string(
            "lyricsProviderOrder",
            "BetterLyrics,Unison,LrcLib,KuGou,SimpMusic,YouTubeSubtitle,YouTube",
        );
        let mut order: Vec<LyricsProvider> = order_str
            .split(',')
            .filter_map(LyricsProvider::parse_token)
            .collect();
        if order.is_empty() {
            order = LyricsProvider::USER_CONFIGURABLE.to_vec();
        }
        order.extend_from_slice(LyricsProvider::ALWAYS_LAST_FALLBACKS);

        let prefer_word = self.settings.get_bool(PREFER_WORD_SYNCED_LYRICS, true);
        let req = LyricsRequest {
            title: &song.title,
            artist: &artist_str,
            duration_ms: song.duration.map(|s| s * 1000),
            album: song.album.as_ref().map(|a| a.name.as_str()),
            video_id: Some(&song.id),
            provider: LyricsProvider::AUTO,
            is_video_context: song.is_video_song(),
        };

        let fetched = self
            .lyrics_client
            .get_lyrics(&req, &order, prefer_word)
            .await?;

        let Some(found) = fetched else {
            return Ok(None);
        };

        let offset = lrc_offset_ms(&found.lyrics) as i32;
        let mut entity = LyricsEntity::new(&song.id, found.lyrics, found.provider);
        entity.offset_ms = offset;
        let _ = self.db.with_conn(|c| upsert_lyrics(c, &entity));
        Ok(Some(entity))
    }

    pub fn parse_and_romanize_lyrics(
        &self,
        entity: &LyricsEntity,
    ) -> (Vec<metrolist_lyrics::models::LyricsEntry>, LyricsTimingKind) {
        let raw = entity
            .user_lyrics
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&entity.lyrics);
        let mut doc = MlxParser::parse(raw);
        let kind = lyrics_timing_kind(&doc.lines);
        if self.settings.get_bool("lyricsRomanize", true) {
            for line in &mut doc.lines {
                if line.romanized_text.is_none() && LyricsRomanizer::needs_romanization(&line.text)
                {
                    line.romanized_text = LyricsRomanizer::auto_romanize(&line.text);
                }
            }
        }
        (doc.lines, kind)
    }

    pub async fn translate_lyrics_for_song(
        &self,
        song_id: &str,
        lines: &[String],
    ) -> Result<Vec<String>> {
        let provider = self
            .settings
            .get_string("lyricsAiProvider", "Google Translate");
        let target_lang = self.settings.get_string("lyricsTranslationLanguage", "en");
        let mode = self.settings.get_string("lyricsTranslationMode", "Literal");
        let api_key = self.settings.get_string("lyricsAiApiKey", "");
        let endpoint = self.settings.get_string("lyricsAiEndpoint", "");
        let model = self.settings.get_string("lyricsAiModel", "");

        let res = self
            .translator
            .translate_lines(
                lines,
                &provider,
                &target_lang,
                &mode,
                &api_key,
                &endpoint,
                &model,
            )
            .await?;

        let translated = res.translated_lines.unwrap_or_default();
        if !translated.is_empty()
            && let Some(mut ent) = self.db.with_conn(|c| lyrics_by_id(c, song_id))?
        {
            ent.translated_lyrics = translated.join("\n");
            ent.translation_language = target_lang;
            ent.translation_mode = mode;
            let _ = self.db.with_conn(|c| upsert_lyrics(c, &ent));
        }
        Ok(translated)
    }

    pub fn record_local_history(&self, song: &SongItem, played_ms: i64) {
        let _ = self.upsert_song_item(song);
        let artists_str = song
            .artists
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let artist_names: Vec<String> = song.artists.iter().map(|a| a.name.clone()).collect();
        let now_ms = now_epoch_ms();
        let _ = self.db.with_conn(|conn| {
            record_history_play(
                conn,
                &song.id,
                &song.title,
                &artists_str,
                Some(&artist_names),
                song.album.as_ref().map(|a| a.name.as_str()),
                song.album.as_ref().and_then(|a| a.id.as_deref()),
                song.duration,
                song.thumbnail.as_deref(),
                played_ms.max(0),
                played_ms > 0,
                "LOCAL",
                now_ms,
                None,
                false,
                None,
                None,
                0,
            )
        });
    }

    pub async fn record_play_and_scrobble(&self, song: &SongItem, played_ms: i64) {
        self.record_local_history(song, played_ms);
        self.scrobble_track_only(song).await;
    }

    pub async fn scrobble_track_only(&self, song: &SongItem) {
        if !self.settings.get_bool("scrobbleEnabled", false) {
            return;
        }
        let now_ms = now_epoch_ms();
        let primary_artist = song
            .artists
            .first()
            .map(|a| a.name.clone())
            .unwrap_or_else(|| "Unknown Artist".into());
        let params = ScrobbleTrackParams {
            artist: primary_artist.clone(),
            track: song.title.clone(),
            album: song.album.as_ref().map(|a| a.name.clone()),
            album_artist: None,
            duration_secs: song.duration,
            timestamp_secs: Some(now_ms / 1000),
        };

        let lfm_key = self.settings.get_string("lastFmApiKey", "");
        let lfm_sec = self.settings.get_string("lastFmApiSecret", "");
        let lfm_sess = self.settings.get_string("lastFmSession", "");
        if !lfm_sess.is_empty() && !lfm_key.is_empty() {
            let client = LastFmClient::new(self.http.clone(), lfm_key, lfm_sec, Some(lfm_sess));
            if client.scrobble(&params, None).await.is_err() {
                let pending = PendingScrobble {
                    id: format!("lfm:{}:{now_ms}", song.id),
                    provider: "lastfm".into(),
                    account: "default".into(),
                    track: params.track.clone(),
                    artist: params.artist.clone(),
                    album: params.album.clone(),
                    album_artist: None,
                    duration: song.duration.map(|d| d as i32),
                    timestamp: now_ms / 1000,
                    attempt_count: 0,
                    next_attempt_at_ms: now_ms + 30_000,
                };
                let _ = self.db.with_conn(|c| upsert_pending_scrobble(c, &pending));
            }
        }

        let librefm_sess = self.settings.get_string("libreFmSession", "");
        if self.settings.get_bool("libreFmEnabled", false) && !librefm_sess.is_empty() {
            let pending = PendingScrobble {
                id: format!("librefm:{}:{now_ms}", song.id),
                provider: "librefm".into(),
                account: "default".into(),
                track: params.track.clone(),
                artist: params.artist.clone(),
                album: params.album.clone(),
                album_artist: None,
                duration: song.duration.map(|d| d as i32),
                timestamp: now_ms / 1000,
                attempt_count: 0,
                next_attempt_at_ms: now_ms + 5_000,
            };
            let _ = self.db.with_conn(|c| upsert_pending_scrobble(c, &pending));
        }

        let lb_tok = self.settings.get_string("listenBrainzToken", "");
        let lb_root = self.settings.get_string(LISTEN_BRAINZ_API_URL, "");
        if self.settings.get_bool("listenBrainzEnabled", false) && !lb_tok.is_empty() {
            let lb = ListenBrainzClient::new(
                self.http.clone(),
                Some(lb_tok),
                (!lb_root.is_empty()).then_some(lb_root.as_str()),
            );
            if lb.scrobble(&params).await.is_err() {
                let pending = PendingScrobble {
                    id: format!("lb:{}:{now_ms}", song.id),
                    provider: "listenbrainz".into(),
                    account: "default".into(),
                    track: params.track,
                    artist: params.artist,
                    album: params.album,
                    album_artist: None,
                    duration: song.duration.map(|d| d as i32),
                    timestamp: now_ms / 1000,
                    attempt_count: 0,
                    next_attempt_at_ms: now_ms + 30_000,
                };
                let _ = self.db.with_conn(|c| upsert_pending_scrobble(c, &pending));
            }
        }
    }

    pub async fn flush_offline_scrobbles(&self) -> Result<DrainSummary> {
        let now_ms = now_epoch_ms();
        let due = self.db.with_conn(|c| due_pending_scrobbles(c, now_ms))?;
        if due.is_empty() {
            return Ok(DrainSummary {
                sent: 0,
                deferred: 0,
                dropped: 0,
            });
        }
        let lfm_key = self.settings.get_string("lastFmApiKey", "");
        let lfm_sec = self.settings.get_string("lastFmApiSecret", "");
        let lfm_sess = self.settings.get_string("lastFmSession", "");
        let lastfm = (!lfm_sess.is_empty() && !lfm_key.is_empty())
            .then(|| LastFmClient::new(self.http.clone(), lfm_key, lfm_sec, Some(lfm_sess)));

        let lb_tok = self.settings.get_string("listenBrainzToken", "");
        let lb_root = self.settings.get_string(LISTEN_BRAINZ_API_URL, "");
        let listenbrainz = (!lb_tok.is_empty()).then(|| {
            ListenBrainzClient::new(
                self.http.clone(),
                Some(lb_tok),
                (!lb_root.is_empty()).then_some(lb_root.as_str()),
            )
        });

        let summary =
            flush_pending_scrobbles(&self.db, lastfm.as_ref(), listenbrainz.as_ref()).await?;
        Ok(summary)
    }

    pub async fn toggle_song_like(&self, song: &SongItem) -> Result<bool> {
        self.upsert_song_item(song)?;
        let now = now_epoch_ms();
        let new_liked = self.db.transaction(|conn| {
            let currently_liked: bool = conn
                .query_row(
                    "SELECT liked FROM song WHERE id = ?1",
                    rusqlite::params![song.id],
                    |r| r.get::<_, i64>(0),
                )
                .unwrap_or(0)
                != 0;
            let target = !currently_liked;
            let liked_date = target.then_some(now);
            conn.execute(
                "UPDATE song SET liked = ?1, likedDate = ?2 WHERE id = ?3",
                rusqlite::params![target as i64, liked_date, song.id],
            )?;
            Ok(target)
        })?;
        if !song.is_local
            && !song.id.starts_with("local_")
            && !self.settings.inner_tube_cookie().trim().is_empty()
        {
            let _ = self.youtube.like_song(&song.id, new_liked).await;
        }
        Ok(new_liked)
    }

    pub fn toggle_song_library(&self, song: &SongItem) -> Result<bool> {
        self.upsert_song_item(song)?;
        let now = now_epoch_ms();
        self.db
            .transaction(|conn| {
                let in_lib: Option<i64> = conn
                    .query_row(
                        "SELECT inLibrary FROM song WHERE id = ?1",
                        rusqlite::params![song.id],
                        |r| r.get(0),
                    )
                    .unwrap_or(None);
                let next = if in_lib.is_some() { None } else { Some(now) };
                conn.execute(
                    "UPDATE song SET inLibrary = ?1 WHERE id = ?2",
                    rusqlite::params![next, song.id],
                )?;
                Ok(next.is_some())
            })
            .map_err(Into::into)
    }

    pub fn set_song_custom_metadata(
        &self,
        song_id: &str,
        custom_title: Option<&str>,
        custom_artist: Option<&str>,
    ) -> Result<()> {
        let ct = custom_title.map(str::trim).filter(|s| !s.is_empty());
        let ca = custom_artist.map(str::trim).filter(|s| !s.is_empty());
        self.db.with_conn(|conn| {
            conn.execute(
                "UPDATE song SET customTitle = ?1, customArtist = ?2, dateModified = ?3 WHERE id = ?4",
                rusqlite::params![ct, ca, now_epoch_ms(), song_id],
            )?;
            Ok(())
        })?;
        Ok(())
    }

    pub fn upsert_song_item(&self, item: &SongItem) -> Result<()> {
        self.db
            .transaction(|conn| {
                let mut entity = SongEntity::new(&item.id, &item.title);
                entity.custom_title = item.custom_title.clone();
                entity.custom_artist = item.custom_artist.clone();
                entity.duration = item.duration.unwrap_or(-1) as i32;
                entity.thumbnail_url = item.thumbnail.clone();
                entity.album_id = item.album.as_ref().and_then(|a| a.id.clone());
                entity.album_name = item.album.as_ref().map(|a| a.name.clone());
                entity.explicit = item.is_explicit;
                entity.explicitness = item.explicitness;
                entity.year = item.year;
                entity.library_add_token = item.library_add_token.clone();
                entity.library_remove_token = item.library_remove_token.clone();
                entity.is_uploaded = item.is_uploaded;
                entity.is_local = item.is_local;
                entity.is_video = item.is_video_song();
                entity.is_episode = item.is_podcast();
                entity.is_unavailable = item.is_unavailable;
                upsert_song(conn, &entity)?;

                if let Some(alb) = &item.album
                    && let Some(aid) = &alb.id
                {
                    let mut ae = AlbumEntity::new(aid, &alb.name);
                    ae.thumbnail_url = item.thumbnail.clone();
                    upsert_album(conn, &ae)?;
                }

                for (pos, a) in item.artists.iter().enumerate() {
                    let aid = a.id.clone().unwrap_or_else(|| {
                        format!(
                            "local_artist_{}",
                            crate::cache::sanitize_filename_component(&a.name)
                        )
                    });
                    let mut ae = ArtistEntity::new(&aid, &a.name);
                    ae.thumbnail_url = a.thumbnail.clone();
                    upsert_artist(conn, &ae)?;
                    upsert_song_artist_map(
                        conn,
                        &SongArtistMap {
                            song_id: item.id.clone(),
                            artist_id: aid,
                            position: pos as i32,
                        },
                    )?;
                }
                Ok(())
            })
            .map_err(Into::into)
    }

    pub fn song_item_from_db(s: &Song) -> SongItem {
        SongItem {
            id: s.song.id.clone(),
            title: s.song.title.clone(),
            custom_title: s.song.custom_title.clone(),
            custom_artist: s.song.custom_artist.clone(),
            thumbnail: s.thumbnail_url().map(str::to_string),
            artists: s
                .artists
                .iter()
                .map(|a| metrolist_innertube::models::ArtistTiny {
                    id: Some(a.id.clone()),
                    name: a.name.clone(),
                    thumbnail: a.thumbnail_url.clone(),
                })
                .collect(),
            album: s
                .album
                .as_ref()
                .map(|a| metrolist_innertube::models::AlbumTiny {
                    id: Some(a.id.clone()),
                    name: a.title.clone(),
                }),
            duration: (s.song.duration > 0).then_some(i64::from(s.song.duration)),
            is_explicit: s.song.explicit,
            playlist_set_video_id: None,
            endpoint_params: None,
            library_add_token: s.song.library_add_token.clone(),
            library_remove_token: s.song.library_remove_token.clone(),
            music_video_type: s
                .song
                .is_episode
                .then_some(metrolist_innertube::MUSIC_VIDEO_TYPE_PODCAST_EPISODE.into()),
            explicitness: s.song.explicitness,
            is_unavailable: s.song.is_unavailable,
            is_uploaded: s.song.is_uploaded,
            is_local: s.song.is_local,
            year: s.song.year,
            upload_entity_id: s.song.upload_entity_id.clone(),
            play_count_text: None,
            is_new: false,
            podcast_id: None,
        }
    }

    pub async fn recognize_from_microphone(&self, duration: Duration) -> Result<RecognitionResult> {
        let pcm = tokio::task::spawn_blocking(move || capture_pcm16_16khz(duration))
            .await
            .map_err(|e| crate::error::CoreError::InvalidInput(e.to_string()))??;
        let locale = YouTubeLocale::resolve(
            &self.settings.content_country(),
            &self.settings.content_language(),
        );
        let signature = metrolist_media::shazam::shazam_signature_from_slice(&pcm);
        let res = self
            .shazam
            .recognize(&signature, (duration.as_millis() as i64).max(1000), &locale)
            .await?;

        let record = RecognitionHistory {
            id: 0,
            track_id: res.track_id.clone(),
            title: res.title.clone(),
            artist: res.artist.clone(),
            album: res.album.clone(),
            cover_art_url: res.cover_art_url.clone(),
            cover_art_hq_url: res.cover_art_hq_url.clone(),
            genre: res.genre.clone(),
            release_date: res.release_date.clone(),
            label: res.label.clone(),
            shazam_url: res.shazam_url.clone(),
            apple_music_url: res.apple_music_url.clone(),
            spotify_url: res.spotify_url.clone(),
            isrc: res.isrc.clone(),
            youtube_video_id: res.youtube_video_id.clone(),
            recognized_at: now_epoch_ms(),
            liked: false,
        };
        let _ = self
            .db
            .with_conn(|c| insert_recognition_history(c, &record));
        Ok(res)
    }

    pub async fn extract_seed_for_song(&self, song: &SongItem) -> Option<u32> {
        let url = song.thumbnail.as_deref()?;
        let bytes = self.image_cache.fetch_or_get(url).await?;
        extract_seed_color_from_image_bytes(&bytes)
    }

    pub async fn check_for_updates(&self, current_version: &str) -> Result<Option<LatestRelease>> {
        let checker = UpdateChecker::new(self.http.clone());
        Ok(checker.check_latest(current_version).await?)
    }

    pub async fn download_update_asset(&self, url: &str, dest: &Path) -> Result<u64> {
        let checker = UpdateChecker::new(self.http.clone());
        Ok(checker.download_windows_asset(url, dest).await?)
    }

    pub fn pending_scrobble_count(&self) -> usize {
        self.db
            .with_conn(|c| {
                let count: i64 =
                    c.query_row("SELECT COUNT(*) FROM pending_scrobble", [], |r| r.get(0))?;
                Ok(usize::try_from(count).unwrap_or(0))
            })
            .unwrap_or(0)
    }

    pub fn export_backup_to(&self, dest: &Path) -> Result<()> {
        export_backup(&self.db, &self.settings, dest)?;
        Ok(())
    }

    pub fn stage_backup_restore(&self, archive: &Path) -> Result<()> {
        stage_restore_archive(archive, &self.paths.pending_restore_dir())?;
        Ok(())
    }

    pub fn smtc_metadata_for(song: Option<&SongItem>) -> SmtcMetadataUpdate {
        match song {
            Some(s) => SmtcMetadataUpdate {
                title: s.title.clone(),
                artist: s
                    .artists
                    .iter()
                    .map(|a| a.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                album: s.album.as_ref().map(|a| a.name.clone()).unwrap_or_default(),
                artwork_url: s.thumbnail.clone(),
            },
            None => SmtcMetadataUpdate::default(),
        }
    }

    pub fn smtc_playback_update(&self) -> SmtcPlaybackUpdate {
        let tel = self.player.telemetry();
        let q = self.queue.lock().expect("queue lock");
        SmtcPlaybackUpdate {
            has_track: q.current().is_some(),
            is_playing: tel.is_playing,
            can_next: q.can_next(),
            can_previous: q.can_previous(),
            position_ms: tel.position_ms,
            duration_ms: tel.duration_ms,
        }
    }

    pub fn save_queue(&self) -> Result<()> {
        let pos = self.player.telemetry().position_ms;
        let q = self.queue.lock().expect("queue lock");
        q.save_to_file(&self.paths.state_dir.join("persisted_queue.json"), pos)
    }

    pub fn clean_shutdown(&self) {
        let _ = self.save_queue();
        let _ = self.settings.flush();
        self.player.stop();
        let _ = self.sentinel.mark_clean_exit();
    }
}

struct WinBotGuardRuntime(Arc<metrolist_win::BotGuardWebViewHost>);

impl BotGuardJsRuntime for WinBotGuardRuntime {
    fn is_available(&self) -> bool {
        self.0.is_available()
    }

    fn evaluate(&self, script: &str) -> metrolist_innertube::Result<String> {
        self.0
            .evaluate(script)
            .map_err(|e| metrolist_innertube::InnerTubeError::Sabr(e.to_string()))
    }

    fn reset(&self) {
        self.0.reset();
    }
}

fn build_personalized_chips(genres: &[String], yt_chips: &[Chip]) -> Vec<Chip> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    for g in genres {
        let trimmed = g.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_ascii_lowercase();
        if seen.insert(key) {
            out.push(Chip {
                title: trimmed.to_string(),
                params: Some(format!("__vibe__:{trimmed}")),
                browse_id: None,
            });
        }
    }

    if seen.insert("discover all".to_string()) {
        out.push(Chip {
            title: "Discover All".to_string(),
            params: Some("__discover_all__".to_string()),
            browse_id: None,
        });
    }

    for c in yt_chips {
        let lower = c.title.trim().to_ascii_lowercase();
        if lower.is_empty() || lower.contains("podcast") {
            continue;
        }
        if seen.insert(lower) {
            out.push(c.clone());
        }
    }

    out
}

pub fn is_non_music_video_title(title: &str) -> bool {
    let l = title.to_ascii_lowercase();
    l.contains("podcast")
        || l.contains("full episode")
        || l.contains("news")
        || l.contains("debate")
        || l.contains("interview")
        || l.contains("talk show")
        || l.contains("reaction")
        || l.contains("audiobook")
        || l.contains("sermon")
        || l.contains("ram leela")
        || l.contains("ramleela")
}

fn is_music_video_candidate(song: &SongItem) -> bool {
    if song.is_podcast() || is_non_music_video_title(&song.title) {
        return false;
    }
    if song.duration.is_some_and(|d| d > 15 * 60) {
        return false;
    }
    let mv_type = song.music_video_type.as_deref();
    matches!(
        mv_type,
        Some(MUSIC_VIDEO_TYPE_ATV) | Some(MUSIC_VIDEO_TYPE_OMV) | None
    ) || song.title.to_ascii_lowercase().contains("official")
}

fn has_word_match(haystack_lower: &str, needle_lower: &str) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    let q_words: Vec<&str> = needle_lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if q_words.is_empty() {
        return haystack_lower.contains(needle_lower);
    }
    let h_words: Vec<&str> = haystack_lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    q_words.iter().all(|qw| h_words.iter().any(|hw| hw == qw))
}

fn is_genuine_song_title_match(song: &SongItem, query_lower: &str) -> bool {
    let title_lower = song.title.to_ascii_lowercase();
    let base_title = title_lower
        .split(&['(', '['][..])
        .next()
        .unwrap_or(&title_lower)
        .trim();
    base_title == query_lower || has_word_match(&title_lower, query_lower)
}

pub fn merge_omv_into_song_page(
    song_page: &mut BrowsePageData,
    video_page: BrowsePageData,
    query: &str,
    cfg: &ContentFilterConfig,
) {
    let q_lower = query.trim().to_ascii_lowercase();
    let mut combined: Vec<SongItem> = Vec::new();
    let mut seen = HashSet::new();

    // 1. Preserve YouTube Music's genuine native `Songs` ranking order FIRST!
    for sec in &song_page.sections {
        for it in &sec.items {
            if let YTItem::Song(s) = it
                && !is_non_music_video_title(&s.title)
                && !is_item_blocked(&YTItem::Song(s.clone()), cfg)
                && seen.insert(s.id.clone())
            {
                combined.push(s.clone());
            }
        }
    }

    // 2. Append deduplicated genuine official music videos (OMV/ATV) whose words match
    //    the query cleanly — never overriding YouTube Music's top results with obscure substring hits!
    let mut matched_videos: Vec<SongItem> = Vec::new();
    for sec in video_page.sections {
        for it in sec.items {
            if let YTItem::Song(s) = it
                && is_music_video_candidate(&s)
                && !is_item_blocked(&YTItem::Song(s.clone()), cfg)
                && (q_lower.is_empty() || is_genuine_song_title_match(&s, &q_lower))
                && seen.insert(s.id.clone())
            {
                matched_videos.push(s);
            }
        }
    }

    // Only promote an exact base-title OMV to slot 0 if YouTube Music's top song was
    // NOT already an exact original match (e.g. only returned an Acoustic Cover / Karaoke).
    let is_derivative_version = |t: &str| {
        t.contains("cover")
            || t.contains("karaoke")
            || t.contains("tribute")
            || t.contains("slowed")
            || t.contains("sped up")
            || t.contains("instrumental")
    };
    let top_is_exact = combined.first().is_some_and(|s| {
        let t = s.title.to_ascii_lowercase();
        let base = t.split(&['(', '['][..]).next().unwrap_or(&t).trim();
        base == q_lower && !is_derivative_version(&t)
    });
    if !q_lower.is_empty()
        && !top_is_exact
        && let Some(omv_pos) = matched_videos.iter().position(|s| {
            s.music_video_type.as_deref() == Some(MUSIC_VIDEO_TYPE_OMV) && {
                let t = s.title.to_ascii_lowercase();
                let base = t.split(&['(', '['][..]).next().unwrap_or(&t).trim();
                base == q_lower && !is_derivative_version(&t)
            }
        })
    {
        let exact_omv = matched_videos.remove(omv_pos);
        combined.insert(0, exact_omv);
    }

    combined.extend(matched_videos);

    if let Some(first_sec) = song_page.sections.first_mut() {
        first_sec.items = combined.into_iter().map(YTItem::Song).collect();
    } else if !combined.is_empty() {
        song_page.sections.push(HomeSection {
            title: "Songs".to_string(),
            browse_id: None,
            params: None,
            items: combined.into_iter().map(YTItem::Song).collect(),
        });
    }
}

pub fn enrich_summary_songs(
    summary: &mut SearchSummaryPage,
    candidates: Vec<SongItem>,
    query: &str,
    cfg: &ContentFilterConfig,
) {
    let q_lower = query.trim().to_ascii_lowercase();
    let mut existing_songs: Vec<SongItem> = Vec::new();
    let mut seen = HashSet::new();

    // Preserve YouTube Music's native `Songs` order verbatim (matches Metrolist & Android!)
    for grp in &summary.summaries {
        if grp.title.eq_ignore_ascii_case("Songs") {
            for it in &grp.items {
                if let YTItem::Song(s) = it
                    && seen.insert(s.id.clone())
                {
                    existing_songs.push(s.clone());
                }
            }
        }
    }

    // Only fill up remaining slots (up to 10) with genuine OMV/ATV matches in native YTM order.
    if existing_songs.len() < 10 {
        for cand in candidates {
            if existing_songs.len() >= 10 {
                break;
            }
            if is_non_music_video_title(&cand.title)
                || is_item_blocked(&YTItem::Song(cand.clone()), cfg)
            {
                continue;
            }
            if !q_lower.is_empty()
                && !is_genuine_song_title_match(&cand, &q_lower)
                && !cand
                    .artists
                    .iter()
                    .any(|a| has_word_match(&a.name.to_ascii_lowercase(), &q_lower))
            {
                continue;
            }
            if seen.insert(cand.id.clone()) {
                existing_songs.push(cand);
            }
        }
    }

    if existing_songs.is_empty() {
        return;
    }

    let song_items: Vec<YTItem> = existing_songs.into_iter().map(YTItem::Song).collect();
    if let Some(grp) = summary
        .summaries
        .iter_mut()
        .find(|g| g.title.eq_ignore_ascii_case("Songs"))
    {
        grp.items = song_items;
    } else {
        let insert_idx = usize::from(summary.summaries.first().is_some_and(|g| g.is_top_result));
        summary.summaries.insert(
            insert_idx,
            metrolist_innertube::models::SearchSummary {
                title: "Songs".to_string(),
                items: song_items,
                is_top_result: false,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personalized_chips_prepend_user_vibes_and_discover_all() {
        let genres = vec!["Phonk".to_string(), "Lo-fi".to_string()];
        let yt = vec![
            Chip {
                title: "Podcasts".to_string(),
                params: Some("pod".to_string()),
                browse_id: None,
            },
            Chip {
                title: "Chill".to_string(),
                params: Some("chill_p".to_string()),
                browse_id: None,
            },
            Chip {
                title: "Lo-fi".to_string(),
                params: Some("yt_lofi".to_string()),
                browse_id: None,
            },
        ];
        let chips = build_personalized_chips(&genres, &yt);
        assert_eq!(chips[0].title, "Phonk");
        assert_eq!(chips[0].params.as_deref(), Some("__vibe__:Phonk"));
        assert_eq!(chips[1].title, "Lo-fi");
        assert_eq!(chips[2].title, "Discover All");
        assert_eq!(chips[2].params.as_deref(), Some("__discover_all__"));
        assert_eq!(chips.len(), 4);
        assert_eq!(chips[3].title, "Chill");
    }

    fn make_test_song(id: &str, title: &str, mv_type: Option<&str>, dur: Option<i64>) -> SongItem {
        SongItem {
            id: id.into(),
            title: title.into(),
            custom_title: None,
            custom_artist: None,
            thumbnail: None,
            artists: vec![],
            album: None,
            duration: dur,
            is_explicit: false,
            playlist_set_video_id: None,
            endpoint_params: None,
            library_add_token: None,
            library_remove_token: None,
            music_video_type: mv_type.map(str::to_string),
            explicitness: None,
            is_unavailable: false,
            is_uploaded: false,
            is_local: false,
            year: None,
            upload_entity_id: None,
            play_count_text: None,
            is_new: false,
            podcast_id: None,
        }
    }

    #[test]
    fn merge_omv_boosts_official_video_and_filters_non_music() {
        let mut song_page = BrowsePageData {
            title: None,
            sections: vec![HomeSection {
                title: "Songs".into(),
                browse_id: None,
                params: None,
                items: vec![YTItem::Song(make_test_song(
                    "cover1",
                    "Blinding Lights (Acoustic Cover)",
                    Some(MUSIC_VIDEO_TYPE_ATV),
                    Some(180),
                ))],
            }],
            continuation: None,
        };
        let video_page = BrowsePageData {
            title: None,
            sections: vec![HomeSection {
                title: "Videos".into(),
                browse_id: None,
                params: None,
                items: vec![
                    YTItem::Song(make_test_song(
                        "omv1",
                        "Blinding Lights",
                        Some(MUSIC_VIDEO_TYPE_OMV),
                        Some(200),
                    )),
                    YTItem::Song(make_test_song(
                        "news1",
                        "Blinding Lights News Debate Podcast",
                        Some(metrolist_innertube::models::MUSIC_VIDEO_TYPE_UGC),
                        Some(1200),
                    )),
                ],
            }],
            continuation: None,
        };
        let cfg = ContentFilterConfig {
            hide_podcasts: true,
            ..Default::default()
        };
        merge_omv_into_song_page(&mut song_page, video_page, "blinding lights", &cfg);
        let items = &song_page.sections[0].items;
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id(), "omv1");
        assert_eq!(items[1].id(), "cover1");
    }

    #[test]
    fn enrich_summary_preserves_ytm_order_and_rejects_substring_noise() {
        let mut summary = SearchSummaryPage {
            summaries: vec![metrolist_innertube::models::SearchSummary {
                title: "Songs".into(),
                items: vec![YTItem::Song(make_test_song(
                    "top_mala",
                    "MALA (feat. Anuel AA)",
                    Some(MUSIC_VIDEO_TYPE_ATV),
                    Some(207),
                ))],
                is_top_result: false,
            }],
            online_search_failed: false,
        };
        let candidates = vec![
            make_test_song("bad_sub", "Malaika", Some(MUSIC_VIDEO_TYPE_ATV), Some(210)),
            make_test_song("obscure", "Mala", Some(MUSIC_VIDEO_TYPE_ATV), Some(180)),
        ];
        let cfg = ContentFilterConfig::default();
        enrich_summary_songs(&mut summary, candidates, "mala", &cfg);
        let items = &summary.summaries[0].items;
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id(), "top_mala");
        assert_eq!(items[1].id(), "obscure");
    }
}
