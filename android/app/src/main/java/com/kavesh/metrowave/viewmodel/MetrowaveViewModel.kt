package com.kavesh.metrowave.viewmodel

import android.annotation.SuppressLint
import android.app.Application
import android.content.ComponentName
import android.content.Intent
import android.content.res.Configuration
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import android.os.Build
import androidx.compose.runtime.Immutable
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.kavesh.metrowave.bridge.MetrowaveBridge
import com.kavesh.metrowave.bridge.NativeEngine
import com.kavesh.metrowave.model.AccountInfoDto
import com.kavesh.metrowave.model.AlbumPageData
import com.kavesh.metrowave.model.ArtistPageData
import com.kavesh.metrowave.model.AutoEqEntryDto
import com.kavesh.metrowave.model.AutoEqIndexDto
import com.kavesh.metrowave.model.BrowsePageData
import com.kavesh.metrowave.model.DbSongDto
import com.kavesh.metrowave.model.EqCatalogDto
import com.kavesh.metrowave.model.EqualizerProfileDto
import com.kavesh.metrowave.model.HomePageData
import com.kavesh.metrowave.model.InitPayloadDto
import com.kavesh.metrowave.model.LibraryDataDto
import com.kavesh.metrowave.model.LibraryToggleResultDto
import com.kavesh.metrowave.model.LikeResultDto
import com.kavesh.metrowave.model.ListenTogetherSnapshotDto
import com.kavesh.metrowave.model.LyricsPayloadDto
import com.kavesh.metrowave.model.MetroJson
import com.kavesh.metrowave.model.PlaylistPageData
import com.kavesh.metrowave.model.PlaylistSummaryDto
import com.kavesh.metrowave.model.QueueSnapshotDto
import com.kavesh.metrowave.model.RecognitionDto
import com.kavesh.metrowave.model.RecognitionMatchDto
import com.kavesh.metrowave.model.SchemeDto
import com.kavesh.metrowave.model.SearchSummaryPage
import com.kavesh.metrowave.model.SettingsSnapshotDto
import com.kavesh.metrowave.model.SleepTimerDto
import com.kavesh.metrowave.model.SongItem
import com.kavesh.metrowave.model.StreamSourceDto
import com.kavesh.metrowave.model.SuggestionsDto
import com.kavesh.metrowave.model.YTItem
import com.kavesh.metrowave.playback.MetrowavePlaybackService
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.builtins.serializer
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import java.util.concurrent.Executors

sealed interface NavDest {
    data object Home : NavDest
    data object Explore : NavDest
    data object Charts : NavDest
    data object Library : NavDest
    data object History : NavDest
    data object Statistics : NavDest
    data object Downloads : NavDest
    data object ListenTogether : NavDest
    data object Recognition : NavDest
    data object Settings : NavDest
    data class Search(val query: String = "") : NavDest
    data class Album(val id: String, val title: String) : NavDest
    data class Artist(val id: String, val name: String) : NavDest
    data class Playlist(val id: String, val title: String) : NavDest
    data class LocalPlaylist(val id: String, val name: String) : NavDest
    data class AutoPlaylist(val kind: AutoPlaylistKind) : NavDest
    data class Browse(val id: String, val title: String, val params: String? = null) : NavDest
}

enum class AutoPlaylistKind(val title: String) {
    Liked("Liked Songs"),
    Downloaded("Downloaded"),
}

enum class LibraryTab { Songs, Playlists, Artists, Albums }
enum class StatsRange { Week, Month, All }

@Immutable
data class MetrowaveUiState(
    val initialized: Boolean = false,
    val initError: String? = null,
    val scheme: SchemeDto = SchemeDto(),
    val settings: SettingsSnapshotDto = SettingsSnapshotDto(),
    val account: AccountInfoDto? = null,
    val dest: NavDest = NavDest.Home,
    val canGoBack: Boolean = false,

    val homePage: HomePageData? = null,
    val homeLoading: Boolean = false,
    val homeError: String? = null,
    val selectedHomeChip: String? = null,

    val explorePage: BrowsePageData? = null,
    val chartsPage: BrowsePageData? = null,
    val detailLoading: Boolean = false,
    val detailError: String? = null,
    val albumPage: AlbumPageData? = null,
    val artistPage: ArtistPageData? = null,
    val playlistPage: PlaylistPageData? = null,
    val browsePage: BrowsePageData? = null,
    val localPlaylistSongs: List<DbSongDto> = emptyList(),

    val searchQuery: String = "",
    val searchFilter: String? = null,
    val searchLoading: Boolean = false,
    val searchSummary: SearchSummaryPage? = null,
    val searchFiltered: BrowsePageData? = null,
    val suggestions: SuggestionsDto? = null,

    val libraryData: LibraryDataDto = LibraryDataDto(),
    val libraryTab: LibraryTab = LibraryTab.Songs,
    val libraryGrid: Boolean = true,
    val statsRange: StatsRange = StatsRange.Month,

    val queue: QueueSnapshotDto = QueueSnapshotDto(),
    val isPlaying: Boolean = false,
    val isBuffering: Boolean = false,
    val positionMs: Long = 0L,
    val durationMs: Long = 0L,
    val speed: Float = 1.0f,
    val pitch: Float = 1.0f,

    val playerSheetOpen: Boolean = false,
    val playerTabIndex: Int = 0, // 0 = Artwork/Controls, 1 = Lyrics, 2 = Queue, 3 = Equalizer
    val lyrics: LyricsPayloadDto? = null,
    val lyricsLoading: Boolean = false,
    val lyricsTranslated: Boolean = false,

    val eqCatalog: EqCatalogDto = EqCatalogDto(),
    val autoEqIndex: List<AutoEqEntryDto> = emptyList(),
    val sleepTimer: SleepTimerDto = SleepTimerDto(),
    val listenTogether: ListenTogetherSnapshotDto = ListenTogetherSnapshotDto(),

    val recognizing: Boolean = false,
    val recognitionResult: RecognitionMatchDto? = null,
    val statusBanner: String? = null,
    val downloadingIds: Set<String> = emptySet(),
    val likedIds: Set<String> = emptySet(),
    val libraryIds: Set<String> = emptySet(),
    val showOnboarding: Boolean = false,
    val onboardingSearchResults: List<YTItem> = emptyList(),
    val onboardingSearching: Boolean = false,
)

class MetrowaveViewModel(app: Application) : AndroidViewModel(app) {
    private val _ui = MutableStateFlow(MetrowaveUiState())
    val ui: StateFlow<MetrowaveUiState> = _ui.asStateFlow()

    private val backStack = ArrayDeque<NavDest>()
    private val bridge = MetrowaveBridge(app.applicationContext)
    private var mediaController: MediaController? = null
    private var tickerJob: Job? = null
    private var foregroundActive = true
    private var sponsorSegments: List<Pair<Long, Long>> = emptyList()
    private var lastPlayedRecordedId: String? = null
    private var lastArtSeed: Long = 0L
    private var loadingContinuation: Boolean = false
    private var streamResolveJob: Job? = null
    private var nextPreloadJob: Job? = null
    private var lyricsFetchJob: Job? = null
    private var lyricsFetchSongId: String? = null

    fun sanitizeBannerMessage(raw: String?): String {
        if (raw.isNullOrBlank()) return "Something went wrong"
        val cleaned = raw.replace(Regex("""(https?://[^\s)"'>\]]+?)\?[^\s)"'>\]]{40,}"""), "$1?[redacted]")
            .replace(Regex("""https?://\S{100,}"""), "[stream URL]")
            .trim()
        return if (cleaned.length > 160) cleaned.take(157) + "..." else cleaned
    }

    fun readPlaybackPositionMs(): Long {
        val player = MetrowavePlaybackService.instance?.getExoPlayer() ?: mediaController
        return player?.currentPosition?.coerceAtLeast(0L) ?: _ui.value.positionMs
    }

    init {
        MetrowavePlaybackService.onTrackCompletedCallback = {
            viewModelScope.launch { onTrackEnded() }
        }
        MetrowavePlaybackService.onMediaItemTransitionCallback = { newMediaId ->
            if (!newMediaId.isNullOrBlank()) {
                viewModelScope.launch { onExoAutoTransitioned(newMediaId) }
            }
        }
        MetrowavePlaybackService.onPlaybackErrorCallback = { msg ->
            viewModelScope.launch {
                val clean = sanitizeBannerMessage(msg)
                _ui.update { it.copy(isBuffering = false, statusBanner = "Stream error: $clean") }
                if (_ui.value.queue.canNext) {
                    skipNext()
                }
            }
        }
        bootstrap()
    }

    private fun bootstrap() {
        viewModelScope.launch {
            val app = getApplication<Application>()
            runCatching {
                val token = SessionToken(app, ComponentName(app, MetrowavePlaybackService::class.java))
                val future = MediaController.Builder(app, token).buildAsync()
                future.addListener(
                    {
                        runCatching {
                            val ctrl = future.get()
                            mediaController = ctrl
                            ctrl.addListener(object : Player.Listener {
                                override fun onIsPlayingChanged(isPlaying: Boolean) {
                                    _ui.update { it.copy(isPlaying = isPlaying) }
                                }

                                override fun onPlaybackStateChanged(playbackState: Int) {
                                    _ui.update {
                                        it.copy(
                                            isBuffering = playbackState == Player.STATE_BUFFERING,
                                        )
                                    }
                                }
                            })
                        }
                    },
                    Executors.newSingleThreadExecutor(),
                )
            }

            val initRes = withContext(Dispatchers.IO) {
                try {
                    NativeEngine.ensureLoaded()
                    val raw = NativeEngine.nativeInit(
                        app.applicationContext,
                        app.filesDir.absolutePath,
                        app.cacheDir.absolutePath,
                        bridge,
                    )
                    NativeEngine.unwrap<InitPayloadDto>(raw)
                } catch (t: Throwable) {
                    Result.failure(t)
                }
            }

            initRes.onSuccess { payload ->
                applySystemThemeHints(0L)
                _ui.update {
                    it.copy(
                        initialized = true,
                        scheme = payload.scheme,
                        settings = payload.settings,
                        queue = payload.queue,
                        account = payload.account,
                        showOnboarding = !payload.settings.onboardingCompleted,
                    )
                }
                applyEqSettingsToService(payload.settings)
                loadHome()
                refreshLibrary()
                refreshEqCatalog()
                startPositionTicker()
            }.onFailure { err ->
                _ui.update {
                    it.copy(initialized = true, initError = err.message ?: "Initialization failed")
                }
            }
        }
    }

    fun onForegroundChanged(active: Boolean) {
        foregroundActive = active
        if (active) startPositionTicker() else tickerJob?.cancel()
    }

    private fun startPositionTicker() {
        tickerJob?.cancel()
        if (!foregroundActive) return
        tickerJob = viewModelScope.launch {
            while (isActive && foregroundActive) {
                val player = MetrowavePlaybackService.instance?.getExoPlayer() ?: mediaController
                if (player != null) {
                    val pos = player.currentPosition.coerceAtLeast(0L)
                    val dur = player.duration.takeIf { it > 0L } ?: 0L
                    val playing = player.isPlaying
                    _ui.update {
                        if (it.positionMs == pos && it.durationMs == dur && it.isPlaying == playing) it
                        else it.copy(positionMs = pos, durationMs = dur, isPlaying = playing)
                    }
                    if (playing && sponsorSegments.isNotEmpty()) {
                        val skipTo = sponsorSegments.firstOrNull { (s, e) -> pos in s until e }?.second
                        if (skipTo != null && (dur <= 0L || skipTo < dur)) {
                            player.seekTo(skipTo)
                        }
                    }
                    val curSong = currentSong()
                    if (playing && curSong != null && pos >= 12_000L && lastPlayedRecordedId != curSong.id) {
                        lastPlayedRecordedId = curSong.id
                        viewModelScope.launch(Dispatchers.IO) {
                            NativeEngine.nativeRecordPlay(MetroJson.encodeToString(curSong), pos)
                        }
                    }
                }
                val interval = if (_ui.value.playerSheetOpen) 450L else 1000L
                delay(interval)
            }
        }
    }

    fun currentSong(): SongItem? {
        val q = _ui.value.queue
        return q.entries.getOrNull(q.currentIndex)?.song
    }

    private fun applySystemThemeHints(artworkSeed: Long = 0L) {
        val app = getApplication<Application>()
        val night = (app.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
            Configuration.UI_MODE_NIGHT_YES
        val dynamicSeed = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            runCatching {
                app.getColor(android.R.color.system_accent1_500).toLong() and 0xFFFFFFFFL
            }.getOrDefault(0L)
        } else {
            0L
        }
        viewModelScope.launch(Dispatchers.IO) {
            val raw = NativeEngine.nativeSetThemeHints(dynamicSeed, night, artworkSeed)
            NativeEngine.unwrap<SchemeDto>(raw).onSuccess { s ->
                _ui.update { it.copy(scheme = s) }
            }
        }
    }

    fun navigate(dest: NavDest, pushBackStack: Boolean = true) {
        val cur = _ui.value.dest
        if (cur == dest) return
        if (pushBackStack) backStack.addLast(cur)
        _ui.update { it.copy(dest = dest, canGoBack = backStack.isNotEmpty(), detailError = null) }
        when (dest) {
            NavDest.Home -> if (_ui.value.homePage == null) loadHome()
            NavDest.Explore -> if (_ui.value.explorePage == null) loadExplore()
            NavDest.Charts -> if (_ui.value.chartsPage == null) loadCharts()
            NavDest.Library, NavDest.History, NavDest.Statistics, NavDest.Downloads -> refreshLibrary()
            is NavDest.Album -> loadAlbum(dest.id)
            is NavDest.Artist -> loadArtist(dest.id)
            is NavDest.Playlist -> loadPlaylist(dest.id)
            is NavDest.LocalPlaylist -> loadLocalPlaylist(dest.id)
            is NavDest.Browse -> loadBrowse(dest.id, dest.params)
            is NavDest.Search -> if (dest.query.isNotBlank()) submitSearch(dest.query)
            else -> {}
        }
    }

    fun navigateBack(): Boolean {
        if (_ui.value.playerSheetOpen) {
            _ui.update { it.copy(playerSheetOpen = false) }
            return true
        }
        val prev = backStack.removeLastOrNull() ?: return false
        navigate(prev, pushBackStack = false)
        return true
    }

    fun openItem(item: YTItem, sectionSongs: List<SongItem> = emptyList()) {
        when (item) {
            is YTItem.Song -> {
                val song = item.toSongItem()
                playSongWithRadio(song, "Radio")
            }
            is YTItem.Album -> navigate(NavDest.Album(item.id, item.title))
            is YTItem.Artist -> navigate(NavDest.Artist(item.id, item.title))
            is YTItem.Playlist -> navigate(NavDest.Playlist(item.id, item.title))
            is YTItem.Browse -> navigate(NavDest.Browse(item.id, item.title, item.params))
            is YTItem.Podcast -> navigate(NavDest.Playlist(item.id, item.title))
            is YTItem.Episode -> {
                val song = SongItem(
                    id = item.id,
                    title = item.title,
                    thumbnail = item.thumbnail,
                    artists = item.author?.let { listOf(it) } ?: emptyList(),
                    duration = item.duration,
                )
                playSongList(listOf(song), 0, item.title)
            }
        }
    }

    fun playSongWithRadio(song: SongItem, sourceTitle: String? = "Radio") {
        viewModelScope.launch {
            val payload = MetroJson.encodeToString(
                buildJsonObject {
                    put("action", "playList")
                    put("songs", MetroJson.encodeToJsonElement(kotlinx.serialization.builtins.ListSerializer(SongItem.serializer()), listOf(song)))
                    put("startIndex", 0)
                    sourceTitle?.let { put("sourceTitle", it) }
                },
            )
            mutateQueueAndStartCurrent(payload, autoplay = true)
            launch(Dispatchers.IO) {
                val raw = NativeEngine.nativeStartRadio(MetroJson.encodeToString(song))
                NativeEngine.unwrap<QueueSnapshotDto>(raw).onSuccess { q ->
                    _ui.update { it.copy(queue = q) }
                    val nextSong = q.entries.getOrNull(q.currentIndex + 1)?.song
                    if (nextSong != null) {
                        NativeEngine.nativePreloadNext(MetroJson.encodeToString(nextSong))
                    }
                }
            }
        }
    }

    private fun maybeLoadRadioContinuation(q: QueueSnapshotDto) {
        if (!q.hasContinuation || loadingContinuation) return
        if (q.currentIndex < 0 || q.entries.size - q.currentIndex > 3) return
        loadingContinuation = true
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val raw = NativeEngine.nativeLoadRadioContinuation()
                NativeEngine.unwrap<QueueSnapshotDto>(raw).onSuccess { updated ->
                    _ui.update { it.copy(queue = updated) }
                }
            } finally {
                loadingContinuation = false
            }
        }
    }

    fun loadHome(continuation: String? = null, params: String? = null, chipTitle: String? = null) {
        viewModelScope.launch {
            val normalizedChip = chipTitle?.takeIf { it.isNotBlank() }
            _ui.update { cur ->
                val nextChip = when {
                    continuation != null -> cur.selectedHomeChip
                    params == null && chipTitle == null -> null
                    chipTitle == "" -> null
                    else -> normalizedChip
                }
                cur.copy(homeLoading = true, homeError = null, selectedHomeChip = nextChip)
            }
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<HomePageData>(NativeEngine.nativeLoadHome(continuation, params))
            }
            res.onSuccess { page ->
                _ui.update { cur ->
                    val merged = if (continuation != null && cur.homePage != null) {
                        cur.homePage.copy(
                            sections = cur.homePage.sections + page.sections,
                            continuation = page.continuation,
                        )
                    } else {
                        page
                    }
                    cur.copy(homePage = merged, homeLoading = false)
                }
            }.onFailure { err ->
                _ui.update { it.copy(homeLoading = false, homeError = err.message) }
            }
        }
    }

    fun loadExplore() {
        viewModelScope.launch {
            _ui.update { it.copy(detailLoading = true, detailError = null) }
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<BrowsePageData>(NativeEngine.nativeLoadExplore())
            }
            res.onSuccess { p -> _ui.update { it.copy(explorePage = p, detailLoading = false) } }
                .onFailure { e -> _ui.update { it.copy(detailLoading = false, detailError = e.message) } }
        }
    }

    fun loadCharts() {
        viewModelScope.launch {
            _ui.update { it.copy(detailLoading = true, detailError = null) }
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<BrowsePageData>(NativeEngine.nativeLoadCharts())
            }
            res.onSuccess { p -> _ui.update { it.copy(chartsPage = p, detailLoading = false) } }
                .onFailure { e -> _ui.update { it.copy(detailLoading = false, detailError = e.message) } }
        }
    }

    private fun loadAlbum(id: String) {
        viewModelScope.launch {
            _ui.update { it.copy(detailLoading = true, detailError = null, albumPage = null) }
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<AlbumPageData>(NativeEngine.nativeLoadAlbum(id))
            }
            res.onSuccess { p -> _ui.update { it.copy(albumPage = p, detailLoading = false) } }
                .onFailure { e -> _ui.update { it.copy(detailLoading = false, detailError = e.message) } }
        }
    }

    private fun loadArtist(id: String) {
        viewModelScope.launch {
            _ui.update { it.copy(detailLoading = true, detailError = null, artistPage = null) }
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<ArtistPageData>(NativeEngine.nativeLoadArtist(id))
            }
            res.onSuccess { p -> _ui.update { it.copy(artistPage = p, detailLoading = false) } }
                .onFailure { e -> _ui.update { it.copy(detailLoading = false, detailError = e.message) } }
        }
    }

    private fun loadPlaylist(id: String) {
        viewModelScope.launch {
            _ui.update { it.copy(detailLoading = true, detailError = null, playlistPage = null) }
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<PlaylistPageData>(NativeEngine.nativeLoadPlaylist(id))
            }
            res.onSuccess { p -> _ui.update { it.copy(playlistPage = p, detailLoading = false) } }
                .onFailure { e -> _ui.update { it.copy(detailLoading = false, detailError = e.message) } }
        }
    }

    private fun loadLocalPlaylist(id: String) {
        viewModelScope.launch {
            _ui.update { it.copy(detailLoading = true, localPlaylistSongs = emptyList()) }
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrapList(
                    NativeEngine.nativePlaylistAction("songs", id, ""),
                    DbSongDto.serializer(),
                )
            }
            res.onSuccess { items -> _ui.update { it.copy(localPlaylistSongs = items, detailLoading = false) } }
                .onFailure { e -> _ui.update { it.copy(detailLoading = false, detailError = e.message) } }
        }
    }

    fun loadBrowse(id: String, params: String? = null, continuation: String? = null) {
        viewModelScope.launch {
            _ui.update {
                it.copy(
                    detailLoading = true,
                    detailError = null,
                    browsePage = if (continuation == null) null else it.browsePage,
                )
            }
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<BrowsePageData>(NativeEngine.nativeBrowse(id, params, continuation))
            }
            res.onSuccess { p ->
                _ui.update { cur ->
                    val merged = if (continuation != null && cur.browsePage != null) {
                        cur.browsePage.copy(sections = cur.browsePage.sections + p.sections, continuation = p.continuation)
                    } else p
                    cur.copy(browsePage = merged, detailLoading = false)
                }
            }.onFailure { e ->
                _ui.update { it.copy(detailLoading = false, detailError = e.message) }
            }
        }
    }

    fun onSearchInputChanged(q: String) {
        _ui.update { it.copy(searchQuery = q) }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<SuggestionsDto>(NativeEngine.nativeSearchSuggestions(q))
            }
            res.onSuccess { sug -> _ui.update { it.copy(suggestions = sug) } }
        }
    }

    fun submitSearch(query: String = _ui.value.searchQuery) {
        val clean = query.trim()
        if (clean.isEmpty()) return
        _ui.update { it.copy(searchQuery = clean, searchLoading = true, detailError = null) }
        if (_ui.value.dest !is NavDest.Search) {
            navigate(NavDest.Search(clean))
            return
        }
        viewModelScope.launch {
            val flt = _ui.value.searchFilter
            if (flt == null) {
                val res = withContext(Dispatchers.IO) {
                    NativeEngine.unwrap<SearchSummaryPage>(NativeEngine.nativeSearchSummary(clean))
                }
                res.onSuccess { s ->
                    val ranked = s.copy(
                        summaries = s.summaries.map { grp ->
                            if (grp.isTopResult || grp.items.size <= 1) grp
                            else grp.copy(items = rankItemsByPreferences(grp.items))
                        },
                    )
                    _ui.update { it.copy(searchSummary = ranked, searchFiltered = null, searchLoading = false) }
                }.onFailure { e ->
                    _ui.update { it.copy(searchLoading = false, detailError = e.message) }
                }
            } else {
                val res = withContext(Dispatchers.IO) {
                    NativeEngine.unwrap<BrowsePageData>(NativeEngine.nativeSearchFiltered(clean, flt, null))
                }
                res.onSuccess { p ->
                    val ranked = p.copy(
                        sections = p.sections.map { sec ->
                            sec.copy(items = rankItemsByPreferences(sec.items))
                        },
                    )
                    _ui.update { it.copy(searchFiltered = ranked, searchLoading = false) }
                }.onFailure { e ->
                    _ui.update { it.copy(searchLoading = false, detailError = e.message) }
                }
            }
        }
    }

    private fun rankItemsByPreferences(items: List<YTItem>): List<YTItem> {
        val prefs = _ui.value.settings
        val genres = prefs.preferredGenres.split(',').map { it.trim().lowercase() }.filter { it.isNotEmpty() }
        val seedTerms = runCatching {
            val arr = MetroJson.parseToJsonElement(prefs.favoriteSeedsJson)
            if (arr is kotlinx.serialization.json.JsonArray) {
                arr.mapNotNull { el ->
                    (el as? kotlinx.serialization.json.JsonObject)?.get("title")?.toString()?.trim('"')?.lowercase()
                }
            } else emptyList()
        }.getOrDefault(emptyList())
        if (genres.isEmpty() && seedTerms.isEmpty()) return items

        return items.withIndex().sortedByDescending { (idx, item) ->
            val hay = "${item.itemTitle} ${item.itemSubtitle}".lowercase()
            var score = (items.size - idx) // preserve YouTube's base relevance
            if (genres.any { hay.contains(it) }) score += 4
            if (seedTerms.any { it.length >= 3 && hay.contains(it) }) score += 6
            score
        }.map { it.value }
    }

    fun setSearchFilter(filter: String?) {
        _ui.update { it.copy(searchFilter = filter) }
        submitSearch(_ui.value.searchQuery)
    }

    fun deleteSearchHistory(q: String) {
        viewModelScope.launch(Dispatchers.IO) {
            NativeEngine.nativeDeleteSearchHistory(q)
            onSearchInputChanged(_ui.value.searchQuery)
        }
    }

    fun refreshLibrary() {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<LibraryDataDto>(NativeEngine.nativeGetLibraryData())
            }
            res.onSuccess { lib ->
                val likedSet = lib.likedSongs.mapTo(HashSet()) { it.item.id }
                val libSet = lib.librarySongs.mapTo(HashSet()) { it.item.id }
                _ui.update {
                    it.copy(libraryData = lib, likedIds = likedSet, libraryIds = libSet)
                }
            }
        }
    }

    fun playSongList(songs: List<SongItem>, startIndex: Int, sourceTitle: String? = null) {
        if (songs.isEmpty()) return
        viewModelScope.launch {
            val payload = MetroJson.encodeToString(
                buildJsonObject {
                    put("action", "playList")
                    put("songs", MetroJson.encodeToJsonElement(kotlinx.serialization.builtins.ListSerializer(SongItem.serializer()), songs))
                    put("startIndex", startIndex.coerceIn(0, songs.lastIndex))
                    sourceTitle?.let { put("sourceTitle", it) }
                },
            )
            mutateQueueAndStartCurrent(payload, autoplay = true)
        }
    }

    fun enqueueNext(songs: List<SongItem>, sourceTitle: String? = null) {
        viewModelScope.launch {
            val payload = MetroJson.encodeToString(
                buildJsonObject {
                    put("action", "enqueueNext")
                    put("songs", MetroJson.encodeToJsonElement(kotlinx.serialization.builtins.ListSerializer(SongItem.serializer()), songs))
                    sourceTitle?.let { put("sourceTitle", it) }
                },
            )
            withContext(Dispatchers.IO) {
                NativeEngine.unwrap<QueueSnapshotDto>(NativeEngine.nativeQueueAction(payload))
            }.onSuccess { q ->
                _ui.update { it.copy(queue = q, statusBanner = "Added to play next") }
            }
        }
    }

    fun enqueueEnd(songs: List<SongItem>, sourceTitle: String? = null) {
        viewModelScope.launch {
            val payload = MetroJson.encodeToString(
                buildJsonObject {
                    put("action", "enqueueEnd")
                    put("songs", MetroJson.encodeToJsonElement(kotlinx.serialization.builtins.ListSerializer(SongItem.serializer()), songs))
                    sourceTitle?.let { put("sourceTitle", it) }
                },
            )
            withContext(Dispatchers.IO) {
                NativeEngine.unwrap<QueueSnapshotDto>(NativeEngine.nativeQueueAction(payload))
            }.onSuccess { q ->
                _ui.update { it.copy(queue = q, statusBanner = "Added to queue") }
            }
        }
    }

    fun jumpToQueueIndex(index: Int) {
        viewModelScope.launch {
            mutateQueueAndStartCurrent("""{"action":"jumpTo","index":$index}""", autoplay = true)
        }
    }

    fun skipNext() {
        viewModelScope.launch {
            mutateQueueAndStartCurrent("""{"action":"stepNext"}""", autoplay = true)
        }
    }

    fun skipPrevious() {
        val player = MetrowavePlaybackService.instance?.getExoPlayer() ?: mediaController
        if (player != null && player.currentPosition > 3_500L) {
            player.seekTo(0L)
            return
        }
        viewModelScope.launch {
            mutateQueueAndStartCurrent("""{"action":"stepPrevious"}""", autoplay = true)
        }
    }

    private suspend fun onExoAutoTransitioned(mediaId: String) {
        val q = _ui.value.queue
        val cur = q.entries.getOrNull(q.currentIndex)?.song
        if (cur?.id == mediaId) return
        val targetIdx = q.entries.indexOfFirst { it.song.id == mediaId }
        if (targetIdx < 0) return
        val res = withContext(Dispatchers.IO) {
            NativeEngine.unwrap<QueueSnapshotDto>(
                NativeEngine.nativeQueueAction("""{"action":"jumpTo","index":$targetIdx}"""),
            )
        }
        val updated = res.getOrNull() ?: return
        val song = updated.entries.getOrNull(updated.currentIndex)?.song ?: return
        lastPlayedRecordedId = null
        sponsorSegments = emptyList()
        _ui.update {
            it.copy(
                queue = updated,
                positionMs = 0L,
                isBuffering = false,
                isPlaying = true,
                durationMs = (song.duration ?: 0L) * 1000L,
                lyrics = null,
                lyricsLoading = false,
                lyricsTranslated = false,
            )
        }
        fetchLyricsForCurrent(false)
        maybeLoadRadioContinuation(updated)
        scheduleNextTrackPreload(updated)
        if (_ui.value.settings.dynamicTheme && song.thumbnail != null) {
            viewModelScope.launch(Dispatchers.IO) {
                NativeEngine.unwrap<SchemeDto>(NativeEngine.nativeGetPalette(song.thumbnail))
                    .onSuccess { s ->
                        if (currentSong()?.id == song.id) {
                            lastArtSeed = s.sourceColor
                            _ui.update { it.copy(scheme = s) }
                        }
                    }
            }
        }
    }

    private fun scheduleNextTrackPreload(q: QueueSnapshotDto) {
        val nextSong = q.entries.getOrNull(q.currentIndex + 1)?.song ?: return
        nextPreloadJob?.cancel()
        nextPreloadJob = viewModelScope.launch {
            val nextJson = MetroJson.encodeToString(nextSong)
            val nextRes = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<StreamSourceDto>(NativeEngine.nativeResolveStream(nextJson, false))
            }
            nextRes.onSuccess { nextSrc ->
                // Guard: only enqueue if queue is still on the song right before nextSong.
                val curQ = _ui.value.queue
                if (curQ.entries.getOrNull(curQ.currentIndex + 1)?.song?.id == nextSong.id) {
                    MetrowavePlaybackService.instance?.queueNextResolvedSource(nextSong, nextSrc)
                }
            }
        }
    }

    private suspend fun onTrackEnded() {
        val timer = _ui.value.sleepTimer
        if (timer.active && timer.stopOnSongEnd) {
            withContext(Dispatchers.IO) { NativeEngine.nativeSleepTimer("cancel", 0) }
            _ui.update { it.copy(sleepTimer = SleepTimerDto()) }
            return
        }
        val q = _ui.value.queue
        if (q.canNext) {
            skipNext()
        } else if (q.hasContinuation) {
            maybeLoadRadioContinuation(q)
            delay(800)
            if (_ui.value.queue.canNext) {
                skipNext()
            }
        }
    }

    fun toggleShuffle() {
        viewModelScope.launch {
            withContext(Dispatchers.IO) {
                NativeEngine.unwrap<QueueSnapshotDto>(NativeEngine.nativeQueueAction("""{"action":"toggleShuffle"}"""))
            }.onSuccess { q -> _ui.update { it.copy(queue = q) } }
        }
    }

    fun cycleRepeat() {
        viewModelScope.launch {
            withContext(Dispatchers.IO) {
                NativeEngine.unwrap<QueueSnapshotDto>(NativeEngine.nativeQueueAction("""{"action":"cycleRepeat"}"""))
            }.onSuccess { q -> _ui.update { it.copy(queue = q) } }
        }
    }

    fun removeFromQueue(index: Int) {
        viewModelScope.launch {
            withContext(Dispatchers.IO) {
                NativeEngine.unwrap<QueueSnapshotDto>(NativeEngine.nativeQueueAction("""{"action":"removeAt","index":$index}"""))
            }.onSuccess { q -> _ui.update { it.copy(queue = q) } }
        }
    }

    private suspend fun mutateQueueAndStartCurrent(actionJson: String, autoplay: Boolean) {
        val res = withContext(Dispatchers.IO) {
            NativeEngine.unwrap<QueueSnapshotDto>(NativeEngine.nativeQueueAction(actionJson))
        }
        val q = res.getOrElse { err ->
            _ui.update { it.copy(statusBanner = err.message) }
            return
        }
        _ui.update { it.copy(queue = q, positionMs = 0L) }
        maybeLoadRadioContinuation(q)
        val song = q.entries.getOrNull(q.currentIndex)?.song ?: return
        startSong(song, autoplay)
    }

    private suspend fun ensurePlaybackService(): MetrowavePlaybackService? {
        MetrowavePlaybackService.instance?.let { return it }
        val app = getApplication<Application>()
        runCatching { app.startService(Intent(app, MetrowavePlaybackService::class.java)) }
        repeat(30) {
            MetrowavePlaybackService.instance?.let { return it }
            delay(50)
        }
        return MetrowavePlaybackService.instance
    }

    private fun startSong(song: SongItem, autoplay: Boolean) {
        lastPlayedRecordedId = null
        sponsorSegments = emptyList()
        lyricsFetchJob?.cancel()
        lyricsFetchSongId = song.id
        streamResolveJob?.cancel()
        _ui.update { it.copy(isBuffering = true, lyrics = null, lyricsLoading = false, lyricsTranslated = false) }
        // Pre-fetch lyrics immediately in parallel with stream resolution.
        fetchLyricsForCurrent(false)
        streamResolveJob = viewModelScope.launch {
            val songJson = MetroJson.encodeToString(song)
            val streamRes = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<StreamSourceDto>(NativeEngine.nativeResolveStream(songJson, false))
            }
            if (currentSong()?.id != song.id) {
                return@launch
            }
            streamRes.onSuccess { src ->
                val svc = ensurePlaybackService()
                if (currentSong()?.id != song.id) {
                    return@onSuccess
                }
                if (svc != null) {
                    svc.playResolvedSource(song, src, autoplay)
                } else {
                    _ui.update { it.copy(statusBanner = "Playback service unavailable") }
                }
                _ui.update {
                    it.copy(
                        isBuffering = false,
                        isPlaying = autoplay,
                        durationMs = src.durationMsHint ?: ((song.duration ?: 0L) * 1000L),
                    )
                }
                val nextQ = _ui.value.queue
                scheduleNextTrackPreload(nextQ)
                if (_ui.value.settings.dynamicTheme && song.thumbnail != null) {
                    launch(Dispatchers.IO) {
                        NativeEngine.unwrap<SchemeDto>(NativeEngine.nativeGetPalette(song.thumbnail))
                            .onSuccess { s ->
                                if (currentSong()?.id == song.id) {
                                    lastArtSeed = s.sourceColor
                                    _ui.update { it.copy(scheme = s) }
                                }
                            }
                    }
                } else {
                    lastArtSeed = 0L
                }
                if (_ui.value.settings.sponsorBlockEnabled) {
                    launch(Dispatchers.IO) {
                        val raw = NativeEngine.nativeGetSponsorBlock(songJson)
                        NativeEngine.unwrap<List<List<Long>>>(raw).onSuccess { pairs ->
                            if (currentSong()?.id == song.id) {
                                sponsorSegments = pairs.mapNotNull { p ->
                                    if (p.size >= 2) p[0] to p[1] else null
                                }
                            }
                        }
                    }
                }
            }.onFailure { err ->
                if (currentSong()?.id == song.id) {
                    _ui.update {
                        it.copy(
                            isBuffering = false,
                            statusBanner = "Playback error: ${sanitizeBannerMessage(err.message)}",
                        )
                    }
                }
            }
        }
    }

    fun togglePlayPause() {
        val player = MetrowavePlaybackService.instance?.getExoPlayer() ?: mediaController
        if (player == null || player.mediaItemCount == 0) {
            currentSong()?.let { startSong(it, autoplay = true) }
            return
        }
        if (player.isPlaying) {
            player.pause()
        } else {
            player.play()
        }
        _ui.update { it.copy(isPlaying = player.isPlaying) }
    }

    fun seekTo(ms: Long) {
        val player = MetrowavePlaybackService.instance?.getExoPlayer() ?: mediaController ?: return
        player.seekTo(ms.coerceAtLeast(0L))
        _ui.update { it.copy(positionMs = ms.coerceAtLeast(0L)) }
    }

    fun setTempo(speed: Float, pitch: Float) {
        _ui.update { it.copy(speed = speed, pitch = pitch) }
        MetrowavePlaybackService.instance?.setTempo(speed, pitch)
    }

    fun setPlayerSheetOpen(open: Boolean, tabIndex: Int? = null) {
        _ui.update {
            it.copy(
                playerSheetOpen = open,
                playerTabIndex = tabIndex ?: it.playerTabIndex,
            )
        }
        if (open && (_ui.value.playerTabIndex == 1) && _ui.value.lyrics == null) {
            fetchLyricsForCurrent(false)
        }
    }

    fun setPlayerTab(idx: Int) {
        _ui.update { it.copy(playerTabIndex = idx) }
        if (idx == 1 && _ui.value.lyrics == null) {
            fetchLyricsForCurrent(false)
        }
    }

    fun fetchLyricsForCurrent(forceRefresh: Boolean) {
        val song = currentSong() ?: return
        val targetSongId = song.id
        lyricsFetchJob?.cancel()
        lyricsFetchSongId = targetSongId
        lyricsFetchJob = viewModelScope.launch {
            _ui.update { it.copy(lyricsLoading = true) }
            val songJson = MetroJson.encodeToString(song)
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrapNullable<LyricsPayloadDto>(
                    NativeEngine.nativeFetchLyrics(songJson, forceRefresh),
                )
            }
            if (currentSong()?.id != targetSongId || lyricsFetchSongId != targetSongId) {
                return@launch
            }
            res.onSuccess { lyr ->
                _ui.update { it.copy(lyrics = lyr, lyricsLoading = false, lyricsTranslated = false) }
            }.onFailure {
                _ui.update { it.copy(lyricsLoading = false) }
            }
        }
    }

    fun translateCurrentLyrics() {
        val song = currentSong() ?: return
        val lyr = _ui.value.lyrics ?: return
        viewModelScope.launch {
            val texts = lyr.lines.map { it.text }
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrapList(
                    NativeEngine.nativeTranslateLyrics(song.id, MetroJson.encodeToString(texts)),
                    String.serializer(),
                )
            }
            res.onSuccess { translated ->
                _ui.update { cur ->
                    cur.lyrics?.let { old ->
                        val updatedLines = old.lines.mapIndexed { idx, line ->
                            line.copy(translatedText = translated.getOrNull(idx))
                        }
                        cur.copy(
                            lyrics = old.copy(lines = updatedLines, translatedLines = translated),
                            lyricsTranslated = true,
                        )
                    } ?: cur
                }
            }
        }
    }

    fun toggleLike(song: SongItem) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<LikeResultDto>(NativeEngine.nativeToggleLike(MetroJson.encodeToString(song)))
            }
            res.onSuccess { r ->
                _ui.update { cur ->
                    val next = cur.likedIds.toMutableSet()
                    if (r.liked) next.add(song.id) else next.remove(song.id)
                    cur.copy(likedIds = next)
                }
                refreshLibrary()
            }
        }
    }

    fun toggleLibrary(song: SongItem) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<LibraryToggleResultDto>(
                    NativeEngine.nativeToggleLibrary(MetroJson.encodeToString(song)),
                )
            }
            res.onSuccess { r ->
                _ui.update { cur ->
                    val next = cur.libraryIds.toMutableSet()
                    if (r.inLibrary) next.add(song.id) else next.remove(song.id)
                    cur.copy(libraryIds = next, statusBanner = if (r.inLibrary) "Added to library" else "Removed from library")
                }
                refreshLibrary()
            }
        }
    }

    fun downloadSong(song: SongItem) {
        if (_ui.value.downloadingIds.contains(song.id)) return
        _ui.update { it.copy(downloadingIds = it.downloadingIds + song.id, statusBanner = "Downloading \"${song.displayTitle()}\"...") }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<kotlinx.serialization.json.JsonObject>(
                    NativeEngine.nativeDownloadSong(MetroJson.encodeToString(song)),
                )
            }
            _ui.update { it.copy(downloadingIds = it.downloadingIds - song.id) }
            res.onSuccess {
                _ui.update { it.copy(statusBanner = "Downloaded \"${song.displayTitle()}\"") }
                refreshLibrary()
            }.onFailure { err ->
                _ui.update { it.copy(statusBanner = "Download failed: ${sanitizeBannerMessage(err.message)}") }
            }
        }
    }

    fun exportDownloadedSong(song: SongItem) {
        viewModelScope.launch {
            val msg = withContext(Dispatchers.IO) {
                val resolved = NativeEngine.unwrap<StreamSourceDto>(
                    NativeEngine.nativeResolveStream(MetroJson.encodeToString(song), false),
                ).getOrNull() ?: return@withContext "Could not locate downloaded file"
                if (!resolved.isLocalFile) {
                    return@withContext "Download the song first before exporting"
                }
                val srcFile = java.io.File(resolved.uri.removePrefix("file://"))
                if (!srcFile.exists()) return@withContext "Downloaded file missing on disk"
                val ext = srcFile.extension.ifBlank { "m4a" }
                val safeName = song.displayTitle().replace(Regex("""[\\/:*?"<>|]"""), "_").take(80)
                val fileName = "$safeName.$ext"
                val mime = if (ext.equals("webm", true) || ext.equals("opus", true)) "audio/webm" else "audio/mp4"
                val app = getApplication<Application>()
                runCatching {
                    if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.Q) {
                        val values = android.content.ContentValues().apply {
                            put(android.provider.MediaStore.Audio.Media.DISPLAY_NAME, fileName)
                            put(android.provider.MediaStore.Audio.Media.MIME_TYPE, mime)
                            put(android.provider.MediaStore.Audio.Media.ARTIST, song.displayArtists())
                            put(android.provider.MediaStore.Audio.Media.TITLE, song.displayTitle())
                            put(android.provider.MediaStore.Audio.Media.RELATIVE_PATH, android.os.Environment.DIRECTORY_MUSIC + "/Metrowave")
                            put(android.provider.MediaStore.Audio.Media.IS_PENDING, 1)
                        }
                        val resolver = app.contentResolver
                        val uri = resolver.insert(android.provider.MediaStore.Audio.Media.EXTERNAL_CONTENT_URI, values)
                            ?: return@runCatching "Failed to create file in Music/"
                        resolver.openOutputStream(uri)?.use { out ->
                            srcFile.inputStream().use { inp -> inp.copyTo(out) }
                        }
                        values.clear()
                        values.put(android.provider.MediaStore.Audio.Media.IS_PENDING, 0)
                        resolver.update(uri, values, null, null)
                        "Exported to Music/Metrowave/$fileName"
                    } else {
                        val dir = java.io.File(
                            android.os.Environment.getExternalStoragePublicDirectory(android.os.Environment.DIRECTORY_MUSIC),
                            "Metrowave",
                        )
                        dir.mkdirs()
                        val dst = java.io.File(dir, fileName)
                        srcFile.copyTo(dst, overwrite = true)
                        "Exported to Music/Metrowave/$fileName"
                    }
                }.getOrElse { "Export failed: ${sanitizeBannerMessage(it.message)}" }
            }
            _ui.update { it.copy(statusBanner = msg) }
        }
    }

    fun deleteDownload(songId: String) {
        viewModelScope.launch {
            withContext(Dispatchers.IO) {
                NativeEngine.unwrapUnit(NativeEngine.nativeDeleteDownload(songId))
            }.onSuccess { refreshLibrary() }
        }
    }

    fun createPlaylist(name: String) {
        if (name.isBlank()) return
        viewModelScope.launch {
            withContext(Dispatchers.IO) {
                NativeEngine.unwrapList(
                    NativeEngine.nativePlaylistAction("create", "", name.trim()),
                    PlaylistSummaryDto.serializer(),
                )
            }.onSuccess { pls ->
                _ui.update { it.copy(libraryData = it.libraryData.copy(playlists = pls), statusBanner = "Created playlist") }
            }
        }
    }

    fun addSongToPlaylist(playlistId: String, song: SongItem) {
        viewModelScope.launch {
            withContext(Dispatchers.IO) {
                NativeEngine.unwrapUnit(
                    NativeEngine.nativePlaylistAction("addSong", playlistId, MetroJson.encodeToString(song)),
                )
            }.onSuccess {
                _ui.update { it.copy(statusBanner = "Added to playlist") }
                refreshLibrary()
            }
        }
    }

    fun refreshEqCatalog() {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<EqCatalogDto>(NativeEngine.nativeGetEqCatalog())
            }
            res.onSuccess { cat -> _ui.update { it.copy(eqCatalog = cat) } }
        }
    }

    fun selectEqPreset(profile: EqualizerProfileDto) {
        val json = MetroJson.encodeToString(profile)
        updateSetting("equalizerProfileJson", "string", json)
        updateSetting("equalizerEnabled", "bool", "true")
    }

    fun loadAutoEqIndex() {
        if (_ui.value.autoEqIndex.isNotEmpty()) return
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<AutoEqIndexDto>(NativeEngine.nativeFetchAutoEqIndex())
            }
            res.onSuccess { idx -> _ui.update { it.copy(autoEqIndex = idx.entries) } }
        }
    }

    fun applyAutoEqEntry(entry: AutoEqEntryDto) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<EqualizerProfileDto>(
                    NativeEngine.nativeFetchAutoEqProfile(MetroJson.encodeToString(entry)),
                )
            }
            res.onSuccess { prof ->
                selectEqPreset(prof)
                _ui.update { it.copy(statusBanner = "Applied AutoEq: ${prof.name}") }
            }
        }
    }

    private fun applyEqSettingsToService(s: SettingsSnapshotDto) {
        val parsedProfile = runCatching {
            if (s.equalizerProfileJson.isNotBlank()) {
                MetroJson.decodeFromString<EqualizerProfileDto>(s.equalizerProfileJson)
            } else null
        }.getOrNull()
        MetrowavePlaybackService.instance?.applyEqAndBoost(s.equalizerEnabled, parsedProfile, s.audioBoostDb)
    }

    fun updateSleepTimer(action: String, minutes: Long = 0L) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<SleepTimerDto>(NativeEngine.nativeSleepTimer(action, minutes))
            }
            res.onSuccess { st -> _ui.update { it.copy(sleepTimer = st) } }
        }
    }

    fun updateSetting(key: String, kind: String, value: String) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<SettingsSnapshotDto>(NativeEngine.nativeUpdateSetting(key, kind, value))
            }
            res.onSuccess { s ->
                _ui.update { it.copy(settings = s) }
                applyEqSettingsToService(s)
                if (key in listOf(
                        "themeMode",
                        "themePaletteStyle",
                        "autoPureBlack",
                        "dynamicTheme",
                        "materialYouEnabled",
                        "selectedThemeColor",
                        "themePreset",
                    )
                ) {
                    val artSeed = if (s.dynamicTheme) lastArtSeed else 0L
                    applySystemThemeHints(artSeed)
                }
                if (key == "contentCountry") {
                    _ui.update { it.copy(explorePage = null, chartsPage = null) }
                    loadHome()
                } else if (key == "hidePodcasts") {
                    if (s.hidePodcasts && (_ui.value.searchFilter == "podcasts" || _ui.value.searchFilter == "episodes")) {
                        _ui.update { it.copy(searchFilter = null) }
                    }
                    _ui.update { it.copy(chartsPage = null, searchSummary = null, searchFiltered = null) }
                    loadHome()
                    if (_ui.value.explorePage != null || _ui.value.dest == NavDest.Explore) {
                        loadExplore()
                    }
                }
            }
        }
    }

    fun selectThemePreset(preset: String) {
        viewModelScope.launch {
            val updates = when (preset) {
                "amoled" -> listOf(
                    Triple("themePreset", "string", "amoled"),
                    Triple("themeMode", "i32", "3"),
                    Triple("autoPureBlack", "bool", "true"),
                )
                "dark_slate" -> listOf(
                    Triple("themePreset", "string", "dark_slate"),
                    Triple("themeMode", "i32", "1"),
                    Triple("autoPureBlack", "bool", "false"),
                )
                "light" -> listOf(
                    Triple("themePreset", "string", "light"),
                    Triple("themeMode", "i32", "0"),
                    Triple("autoPureBlack", "bool", "false"),
                )
                else -> listOf(
                    Triple("themePreset", "string", "system"),
                    Triple("themeMode", "i32", "2"),
                    Triple("autoPureBlack", "bool", "false"),
                )
            }
            var latest: SettingsSnapshotDto? = null
            withContext(Dispatchers.IO) {
                for ((k, kd, v) in updates) {
                    NativeEngine.unwrap<SettingsSnapshotDto>(NativeEngine.nativeUpdateSetting(k, kd, v))
                        .onSuccess { latest = it }
                }
            }
            latest?.let { s ->
                _ui.update { it.copy(settings = s) }
                applySystemThemeHints(if (s.dynamicTheme) lastArtSeed else 0L)
            }
        }
    }

    fun selectAccentColor(argb: Int) {
        viewModelScope.launch {
            var latest: SettingsSnapshotDto? = null
            withContext(Dispatchers.IO) {
                NativeEngine.nativeUpdateSetting("materialYouEnabled", "bool", (argb == 0).toString())
                NativeEngine.unwrap<SettingsSnapshotDto>(
                    NativeEngine.nativeUpdateSetting("selectedThemeColor", "i32", argb.toString()),
                ).onSuccess { latest = it }
            }
            latest?.let { s ->
                _ui.update { it.copy(settings = s) }
                applySystemThemeHints(if (s.dynamicTheme) lastArtSeed else 0L)
            }
        }
    }

    fun toggleMaterialYou(enabled: Boolean) {
        viewModelScope.launch {
            var latest: SettingsSnapshotDto? = null
            withContext(Dispatchers.IO) {
                if (enabled) {
                    NativeEngine.nativeUpdateSetting("selectedThemeColor", "i32", "0")
                }
                NativeEngine.unwrap<SettingsSnapshotDto>(
                    NativeEngine.nativeUpdateSetting("materialYouEnabled", "bool", enabled.toString()),
                ).onSuccess { latest = it }
            }
            latest?.let { s ->
                _ui.update { it.copy(settings = s) }
                applySystemThemeHints(if (s.dynamicTheme) lastArtSeed else 0L)
            }
        }
    }

    fun openOnboarding() {
        _ui.update { it.copy(showOnboarding = true) }
    }

    fun skipOnboarding() {
        val s = _ui.value.settings
        saveOnboarding(
            country = s.contentCountry.ifBlank { "US" },
            genres = s.preferredGenres.split(',').map { it.trim() }.filter { it.isNotEmpty() },
            seeds = emptyList(),
            completed = true,
        )
    }

    fun searchOnboardingSeeds(query: String) {
        val q = query.trim()
        if (q.isEmpty()) {
            _ui.update { it.copy(onboardingSearchResults = emptyList(), onboardingSearching = false) }
            return
        }
        _ui.update { it.copy(onboardingSearching = true) }
        viewModelScope.launch {
            val (artistsRes, songsRes) = withContext(Dispatchers.IO) {
                val artistsDef = async {
                    NativeEngine.unwrap<BrowsePageData>(NativeEngine.nativeSearchFiltered(q, "artists", null))
                }
                val songsDef = async {
                    NativeEngine.unwrap<BrowsePageData>(NativeEngine.nativeSearchFiltered(q, "songs", null))
                }
                artistsDef.await() to songsDef.await()
            }
            val artists = artistsRes.getOrNull()?.sections?.flatMap { it.items }.orEmpty().take(5)
            val songs = songsRes.getOrNull()?.sections?.flatMap { it.items }.orEmpty().take(12)
            val combined = (artists + songs).distinctBy { it.itemId }.take(16)
            if (artistsRes.isSuccess || songsRes.isSuccess) {
                _ui.update { it.copy(onboardingSearchResults = combined, onboardingSearching = false) }
            } else {
                _ui.update { it.copy(onboardingSearching = false) }
            }
        }
    }

    fun saveOnboarding(
        country: String,
        genres: List<String>,
        seeds: List<YTItem>,
        completed: Boolean = true,
    ) {
        viewModelScope.launch {
            val genresStr = genres.joinToString(",")
            val seedsJson = MetroJson.encodeToString(
                buildJsonObject { }.let {
                    kotlinx.serialization.json.JsonArray(
                        seeds.map { item ->
                            buildJsonObject {
                                put("id", item.itemId)
                                put("title", item.itemTitle)
                                put("subtitle", item.itemSubtitle)
                                put("kind", if (item is YTItem.Artist) "artist" else "song")
                                item.itemThumb?.let { put("thumbnail", it) }
                            }
                        },
                    )
                },
            )
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<SettingsSnapshotDto>(
                    NativeEngine.nativeSaveOnboarding(country, genresStr, seedsJson, completed),
                )
            }
            res.onSuccess { s ->
                _ui.update {
                    it.copy(
                        settings = s,
                        showOnboarding = false,
                        explorePage = null,
                        chartsPage = null,
                        statusBanner = "Preferences saved! Personalizing your feed...",
                    )
                }
                loadHome()
            }
        }
    }

    fun syncLoginCookies(cookie: String, visitorData: String, dataSyncId: String, authUser: String) {
        viewModelScope.launch {
            withContext(Dispatchers.IO) {
                NativeEngine.nativeSyncCookies(cookie, visitorData, dataSyncId, authUser)
            }
            val rawInit = withContext(Dispatchers.IO) {
                val app = getApplication<Application>()
                NativeEngine.nativeInit(app, app.filesDir.absolutePath, app.cacheDir.absolutePath, bridge)
            }
            NativeEngine.unwrap<InitPayloadDto>(rawInit).onSuccess { p ->
                _ui.update { it.copy(settings = p.settings, account = p.account, statusBanner = "Account updated") }
                loadHome()
                refreshLibrary()
            }
        }
    }

    @SuppressLint("MissingPermission")
    fun recognizeFromMicrophone() {
        if (_ui.value.recognizing) return
        _ui.update { it.copy(recognizing = true, recognitionResult = null) }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                val rate = 16_000
                val secs = 5
                val totalSamples = rate * secs
                val minBuf = AudioRecord.getMinBufferSize(
                    rate,
                    AudioFormat.CHANNEL_IN_MONO,
                    AudioFormat.ENCODING_PCM_16BIT,
                ).coerceAtLeast(4096)
                val recorder = AudioRecord(
                    MediaRecorder.AudioSource.MIC,
                    rate,
                    AudioFormat.CHANNEL_IN_MONO,
                    AudioFormat.ENCODING_PCM_16BIT,
                    minBuf * 2,
                )
                val out = ShortArray(totalSamples)
                try {
                    recorder.startRecording()
                    var offset = 0
                    while (offset < totalSamples) {
                        val read = recorder.read(out, offset, minOf(1024, totalSamples - offset))
                        if (read <= 0) break
                        offset += read
                    }
                    recorder.stop()
                    val sliced = if (offset < totalSamples) out.copyOf(offset) else out
                    NativeEngine.unwrap<RecognitionDto>(
                        NativeEngine.nativeRecognizePcm16(sliced, rate),
                    )
                } finally {
                    recorder.release()
                }
            }
            res.onSuccess { dto ->
                _ui.update { it.copy(recognizing = false, recognitionResult = dto.matchFound) }
            }.onFailure { err ->
                _ui.update { it.copy(recognizing = false, statusBanner = "Recognition failed: ${err.message}") }
            }
        }
    }

    fun dismissRecognition() {
        _ui.update { it.copy(recognitionResult = null) }
    }

    fun dismissBanner() {
        _ui.update { it.copy(statusBanner = null) }
    }

    fun listenTogetherAction(reqJson: String) {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrap<ListenTogetherSnapshotDto>(NativeEngine.nativeListenTogether(reqJson))
            }
            res.onSuccess { lt -> _ui.update { it.copy(listenTogether = lt) } }
                .onFailure { e -> _ui.update { it.copy(statusBanner = e.message) } }
        }
    }

    fun runMaintenance(action: String, path: String = "") {
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                NativeEngine.unwrapUnit(NativeEngine.nativeMaintenance(action, path))
            }
            res.onSuccess {
                _ui.update { it.copy(statusBanner = "Done: $action") }
                refreshLibrary()
            }.onFailure { e ->
                _ui.update { it.copy(statusBanner = e.message) }
            }
        }
    }

    fun setLibraryTab(tab: LibraryTab) {
        _ui.update { it.copy(libraryTab = tab) }
    }

    fun toggleLibraryGrid() {
        _ui.update { it.copy(libraryGrid = !it.libraryGrid) }
    }

    fun setStatsRange(range: StatsRange) {
        _ui.update { it.copy(statsRange = range) }
    }

    override fun onCleared() {
        bridge.destroy()
        mediaController?.release()
        NativeEngine.nativeShutdown()
        super.onCleared()
    }
}
