package com.kavesh.metrowave.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.FileUpload
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Tab
import androidx.compose.material3.TabRow
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kavesh.metrowave.model.SongItem
import com.kavesh.metrowave.ui.components.ArtworkThumb
import com.kavesh.metrowave.ui.components.SongRow
import com.kavesh.metrowave.ui.components.formatDurationMs
import com.kavesh.metrowave.viewmodel.AutoPlaylistKind
import com.kavesh.metrowave.viewmodel.LibraryTab
import com.kavesh.metrowave.viewmodel.MetrowaveUiState
import com.kavesh.metrowave.viewmodel.MetrowaveViewModel
import com.kavesh.metrowave.viewmodel.NavDest
import com.kavesh.metrowave.viewmodel.StatsRange

@Composable
fun LibraryScreen(
    state: MetrowaveUiState,
    vm: MetrowaveViewModel,
    onAddToPlaylist: (SongItem) -> Unit,
) {
    var showCreateDialog by remember { mutableStateOf(false) }
    var newPlaylistName by remember { mutableStateOf("") }
    val activeSongId = vm.currentSong()?.id
    val lib = state.libraryData

    Column(modifier = Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = "Library",
                style = MaterialTheme.typography.headlineSmall,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.weight(1f),
            )
            OutlinedButton(onClick = { showCreateDialog = true }) {
                Icon(Icons.Default.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(4.dp))
                Text("New playlist")
            }
        }

        Row(
            modifier = Modifier.padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            FilterChip(
                selected = false,
                onClick = { vm.navigate(NavDest.AutoPlaylist(AutoPlaylistKind.Liked)) },
                label = { Text("Liked (${lib.likedSongs.size})") },
                leadingIcon = { Icon(Icons.Default.Favorite, contentDescription = null, modifier = Modifier.size(16.dp)) },
            )
            FilterChip(
                selected = false,
                onClick = { vm.navigate(NavDest.AutoPlaylist(AutoPlaylistKind.Downloaded)) },
                label = { Text("Downloaded (${lib.downloadedSongs.size})") },
            )
        }

        TabRow(selectedTabIndex = state.libraryTab.ordinal) {
            LibraryTab.entries.forEach { tab ->
                Tab(
                    selected = state.libraryTab == tab,
                    onClick = { vm.setLibraryTab(tab) },
                    text = { Text(tab.name) },
                )
            }
        }

        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(bottom = 110.dp),
        ) {
            when (state.libraryTab) {
                LibraryTab.Songs -> {
                    val songs = lib.librarySongs.map { it.item }
                    if (songs.isEmpty()) {
                        item(key = "lib_empty_s") {
                            EmptyHint("No songs saved to library yet.")
                        }
                    }
                    itemsIndexed(lib.librarySongs, key = { i, s -> "ls_${s.item.id}_$i" }) { idx, ds ->
                        SongRow(
                            song = ds.item,
                            isPlaying = ds.item.id == activeSongId,
                            isLiked = ds.liked,
                            isDownloaded = ds.downloaded,
                            isDownloading = state.downloadingIds.contains(ds.item.id),
                            onClick = { vm.playSongList(songs, idx, "Library") },
                            onToggleLike = { vm.toggleLike(ds.item) },
                            onEnqueueNext = { vm.enqueueNext(listOf(ds.item)) },
                            onEnqueueEnd = { vm.enqueueEnd(listOf(ds.item)) },
                            onToggleLibrary = { vm.toggleLibrary(ds.item) },
                            onDownload = { vm.downloadSong(ds.item) },
                            onAddToPlaylist = { onAddToPlaylist(ds.item) },
                        )
                    }
                }
                LibraryTab.Playlists -> {
                    if (lib.playlists.isEmpty()) {
                        item(key = "lib_empty_p") { EmptyHint("No playlists yet.") }
                    }
                    items(lib.playlists, key = { "pl_${it.id}" }) { pl ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { vm.navigate(NavDest.LocalPlaylist(pl.id, pl.name)) }
                                .padding(horizontal = 16.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            ArtworkThumb(
                                url = pl.thumbnails.firstOrNull(),
                                contentDescription = pl.name,
                                modifier = Modifier.size(54.dp),
                            )
                            Spacer(Modifier.width(12.dp))
                            Column(Modifier.weight(1f)) {
                                Text(pl.name, style = MaterialTheme.typography.bodyLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text(
                                    "${pl.songCount} songs",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                        }
                    }
                }
                LibraryTab.Artists -> {
                    if (lib.artists.isEmpty()) {
                        item(key = "lib_empty_ar") { EmptyHint("No artists in library yet.") }
                    }
                    items(lib.artists, key = { "ar_${it.id}" }) { ar ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { vm.navigate(NavDest.Artist(ar.id, ar.name)) }
                                .padding(horizontal = 16.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            ArtworkThumb(
                                url = ar.thumbnailUrl,
                                contentDescription = ar.name,
                                circular = true,
                                modifier = Modifier.size(52.dp),
                            )
                            Spacer(Modifier.width(12.dp))
                            Column(Modifier.weight(1f)) {
                                Text(ar.name, style = MaterialTheme.typography.bodyLarge)
                                Text("${ar.songCount} songs", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                        }
                    }
                }
                LibraryTab.Albums -> {
                    if (lib.albums.isEmpty()) {
                        item(key = "lib_empty_al") { EmptyHint("No albums in library yet.") }
                    }
                    items(lib.albums, key = { "al_${it.id}" }) { al ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { vm.navigate(NavDest.Album(al.id, al.title)) }
                                .padding(horizontal = 16.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            ArtworkThumb(
                                url = al.thumbnailUrl,
                                contentDescription = al.title,
                                modifier = Modifier.size(54.dp),
                            )
                            Spacer(Modifier.width(12.dp))
                            Column(Modifier.weight(1f)) {
                                Text(al.title, style = MaterialTheme.typography.bodyLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text(al.artists.ifBlank { "${al.songCount} tracks" }, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                        }
                    }
                }
            }
        }
    }

    if (showCreateDialog) {
        AlertDialog(
            onDismissRequest = { showCreateDialog = false },
            title = { Text("Create playlist") },
            text = {
                OutlinedTextField(
                    value = newPlaylistName,
                    onValueChange = { newPlaylistName = it },
                    label = { Text("Playlist name") },
                    singleLine = true,
                )
            },
            confirmButton = {
                Button(onClick = {
                    vm.createPlaylist(newPlaylistName)
                    newPlaylistName = ""
                    showCreateDialog = false
                }) { Text("Create") }
            },
            dismissButton = {
                TextButton(onClick = { showCreateDialog = false }) { Text("Cancel") }
            },
        )
    }
}

@Composable
fun HistoryScreen(
    state: MetrowaveUiState,
    vm: MetrowaveViewModel,
    onAddToPlaylist: (SongItem) -> Unit,
) {
    val activeSongId = vm.currentSong()?.id
    val historySongs = state.libraryData.history.map { it.song }
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(bottom = 110.dp),
    ) {
        item(key = "hist_hdr") {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("History", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold, modifier = Modifier.weight(1f))
                TextButton(onClick = { vm.runMaintenance("clearHistory") }) { Text("Clear") }
            }
        }
        if (state.libraryData.history.isEmpty()) {
            item(key = "hist_empty") { EmptyHint("Play some songs to populate history.") }
        }
        itemsIndexed(state.libraryData.history, key = { i, h -> "${h.id}_$i" }) { idx, row ->
            SongRow(
                song = row.song,
                isPlaying = row.songId == activeSongId,
                isLiked = state.likedIds.contains(row.songId),
                isDownloaded = state.libraryData.downloadedSongs.any { it.item.id == row.songId },
                isDownloading = state.downloadingIds.contains(row.songId),
                onClick = { vm.playSongList(historySongs, idx, "History") },
                onToggleLike = { vm.toggleLike(row.song) },
                onEnqueueNext = { vm.enqueueNext(listOf(row.song)) },
                onEnqueueEnd = { vm.enqueueEnd(listOf(row.song)) },
                onToggleLibrary = { vm.toggleLibrary(row.song) },
                onDownload = { vm.downloadSong(row.song) },
                onAddToPlaylist = { onAddToPlaylist(row.song) },
            )
        }
    }
}

@Composable
fun StatisticsScreen(state: MetrowaveUiState, vm: MetrowaveViewModel) {
    val stats = when (state.statsRange) {
        StatsRange.Week -> state.libraryData.stats7d
        StatsRange.Month -> state.libraryData.stats30d
        StatsRange.All -> state.libraryData.statsAll
    }
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp, 10.dp, 16.dp, 110.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item(key = "stats_hdr") {
            Text("Statistics", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold)
        }
        item(key = "stats_range") {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(selected = state.statsRange == StatsRange.Week, onClick = { vm.setStatsRange(StatsRange.Week) }, label = { Text("7 Days") })
                FilterChip(selected = state.statsRange == StatsRange.Month, onClick = { vm.setStatsRange(StatsRange.Month) }, label = { Text("30 Days") })
                FilterChip(selected = state.statsRange == StatsRange.All, onClick = { vm.setStatsRange(StatsRange.All) }, label = { Text("All Time") })
            }
        }
        item(key = "stats_cards") {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Card(
                    modifier = Modifier.weight(1f),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
                ) {
                    Column(Modifier.padding(16.dp)) {
                        Text("${stats.playCount}", style = MaterialTheme.typography.headlineMedium, fontWeight = FontWeight.Bold)
                        Text("Total plays", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
                Card(
                    modifier = Modifier.weight(1f),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
                ) {
                    Column(Modifier.padding(16.dp)) {
                        Text(formatDurationMs(stats.playTimeMs), style = MaterialTheme.typography.headlineMedium, fontWeight = FontWeight.Bold)
                        Text("Listening time", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
        }
        if (stats.topSongs.isNotEmpty()) {
            item(key = "top_songs_hdr") {
                Text("Top Songs", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
            }
            itemsIndexed(stats.topSongs, key = { i, s -> "ts_${s.id}_$i" }) { idx, g ->
                Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                    Text("${idx + 1}", modifier = Modifier.width(28.dp), color = MaterialTheme.colorScheme.onSurfaceVariant)
                    ArtworkThumb(url = g.thumbnailUrl, contentDescription = g.title, modifier = Modifier.size(44.dp))
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(g.title, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text("${g.artists} • ${g.playCount} plays", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
        }
        if (stats.topArtists.isNotEmpty()) {
            item(key = "top_art_hdr") {
                Text("Top Artists", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
            }
            itemsIndexed(stats.topArtists, key = { i, a -> "ta_${a.id}_$i" }) { idx, g ->
                Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                    Text("${idx + 1}", modifier = Modifier.width(28.dp), color = MaterialTheme.colorScheme.onSurfaceVariant)
                    ArtworkThumb(url = g.thumbnailUrl, contentDescription = g.title, circular = true, modifier = Modifier.size(44.dp))
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(g.title, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text("${g.playCount} plays • ${formatDurationMs(g.playTimeMs)}", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
        }
    }
}

@Composable
fun DownloadsScreen(state: MetrowaveUiState, vm: MetrowaveViewModel) {
    val activeSongId = vm.currentSong()?.id
    val downloaded = state.libraryData.downloadedSongs
    val songs = downloaded.map { it.item }
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(bottom = 110.dp),
    ) {
        item(key = "dl_hdr") {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("Downloads (${downloaded.size})", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold, modifier = Modifier.weight(1f))
                if (songs.isNotEmpty()) {
                    Button(onClick = { vm.playSongList(songs, 0, "Downloads") }) {
                        Text("Play all")
                    }
                }
            }
        }
        if (downloaded.isEmpty()) {
            item(key = "dl_empty") { EmptyHint("Downloaded songs appear here for offline playback.") }
        }
        itemsIndexed(downloaded, key = { i, ds -> "dl_${ds.item.id}_$i" }) { idx, ds ->
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { vm.playSongList(songs, idx, "Downloads") }
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ArtworkThumb(url = ds.item.thumbnail, contentDescription = ds.item.displayTitle(), modifier = Modifier.size(48.dp))
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text(
                        ds.item.displayTitle(),
                        color = if (ds.item.id == activeSongId) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(ds.item.displayArtists(), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                IconButton(onClick = { vm.exportDownloadedSong(ds.item) }) {
                    Icon(Icons.Default.FileUpload, contentDescription = "Export to Music folder")
                }
                IconButton(onClick = { vm.deleteDownload(ds.item.id) }) {
                    Icon(Icons.Default.Delete, contentDescription = "Remove download")
                }
            }
        }
    }
}

@Composable
fun ListenTogetherScreen(state: MetrowaveUiState, vm: MetrowaveViewModel) {
    var username by remember { mutableStateOf(state.account?.name?.ifBlank { "Listener" } ?: "Listener") }
    var roomInput by remember { mutableStateOf("") }
    val lt = state.listenTogether

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp, 10.dp, 16.dp, 110.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item(key = "lt_hdr") {
            Text("Listen Together", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold)
        }
        item(key = "lt_panel") {
            Card(
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
                shape = RoundedCornerShape(14.dp),
            ) {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    if (!lt.connected) {
                        OutlinedTextField(
                            value = username,
                            onValueChange = { username = it },
                            label = { Text("Display name") },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Button(
                            onClick = {
                                val u = username.trim().ifEmpty { "Listener" }
                                vm.listenTogetherAction("""{"action":"createRoom","username":"$u"}""")
                            },
                            modifier = Modifier.fillMaxWidth(),
                        ) { Text("Create Room") }
                        OutlinedTextField(
                            value = roomInput,
                            onValueChange = { roomInput = it },
                            label = { Text("Room code") },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        OutlinedButton(
                            onClick = {
                                val u = username.trim().ifEmpty { "Listener" }
                                val c = roomInput.trim()
                                if (c.isNotEmpty()) {
                                    vm.listenTogetherAction("""{"action":"joinRoom","roomCode":"$c","username":"$u"}""")
                                }
                            },
                            modifier = Modifier.fillMaxWidth(),
                        ) { Text("Join Room") }
                    } else {
                        Text(
                            text = "Connected Room: ${lt.room?.roomCode ?: "Connecting..."}",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.SemiBold,
                        )
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(onClick = {
                                val tid = vm.currentSong()?.id.orEmpty()
                                vm.listenTogetherAction("""{"action":"sendPlay","trackId":"$tid","positionMs":${state.positionMs}}""")
                            }) {
                                Icon(Icons.Default.PlayArrow, contentDescription = null)
                                Text("Sync Play")
                            }
                            OutlinedButton(onClick = {
                                vm.listenTogetherAction("""{"action":"sendPause","positionMs":${state.positionMs}}""")
                            }) {
                                Icon(Icons.Default.Pause, contentDescription = null)
                                Text("Sync Pause")
                            }
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = { vm.listenTogetherAction("""{"action":"poll"}""") }) {
                                Text("Refresh Room")
                            }
                            TextButton(onClick = { vm.listenTogetherAction("""{"action":"leaveRoom"}""") }) {
                                Text("Leave Room", color = MaterialTheme.colorScheme.error)
                            }
                        }
                    }
                }
            }
        }
        items(lt.events, key = { it }) { ev ->
            Text("• $ev", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@Composable
fun SettingsScreen(
    state: MetrowaveUiState,
    vm: MetrowaveViewModel,
    onOpenLogin: () -> Unit,
) {
    val s = state.settings
    var selectedCategory by remember { mutableStateOf<String?>(null) }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp, 12.dp, 16.dp, 120.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item(key = "set_hdr") {
            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                Text(
                    if (selectedCategory == null) "Settings" else selectedCategory!!,
                    style = MaterialTheme.typography.headlineMedium,
                    fontWeight = FontWeight.Bold,
                    modifier = Modifier.weight(1f),
                )
                if (selectedCategory != null) {
                    TextButton(onClick = { selectedCategory = null }) {
                        Text("All")
                    }
                }
            }
        }
        item(key = "set_acc") {
            Card(
                shape = RoundedCornerShape(22.dp),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(18.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(
                            if (s.signedIn) (s.accountName ?: "YouTube Music Account") else "Not signed in",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.SemiBold,
                        )
                        Text(
                            if (s.signedIn) (s.accountChannelHandle ?: s.accountEmail ?: "Authenticated") else "Sign in for personalized library & likes",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    if (s.signedIn) {
                        OutlinedButton(onClick = { vm.syncLoginCookies("", "", "", "0") }) { Text("Sign out") }
                    } else {
                        Button(onClick = onOpenLogin) { Text("Sign in") }
                    }
                }
            }
        }
        if (selectedCategory == null) {
            item(key = "set_quick_cats") {
                @OptIn(ExperimentalLayoutApi::class)
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    listOf("Appearance", "Player & Audio", "Lyrics", "Content & Privacy", "Storage").forEach { cat ->
                        FilterChip(
                            selected = selectedCategory == cat,
                            onClick = { selectedCategory = cat },
                            label = { Text(cat) },
                        )
                    }
                }
            }
        }
        if (selectedCategory == null || selectedCategory == "Appearance") {
            item(key = "set_theme") {
                @OptIn(ExperimentalLayoutApi::class)
                SettingSection("Appearance & Themes") {
                    Text("Theme Preset", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    val currentPreset = when {
                        s.themePreset == "dark_slate" && s.themeMode == 1 -> "dark_slate"
                        s.themeMode == 3 || s.pureBlack -> "amoled"
                        s.themeMode == 0 -> "light"
                        s.themeMode == 2 -> "system"
                        else -> "dark_slate"
                    }
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        listOf(
                            "amoled" to "AMOLED Black",
                            "dark_slate" to "Dark Slate",
                            "light" to "Light",
                            "system" to "System",
                        ).forEach { (preset, label) ->
                            FilterChip(
                                selected = currentPreset == preset,
                                onClick = { vm.selectThemePreset(preset) },
                                label = { Text(label) },
                            )
                        }
                    }
                    SettingSwitch("Pure Black in dark mode", s.pureBlack) {
                        vm.updateSetting("autoPureBlack", "bool", it.toString())
                    }
                    SettingSwitch("Album-art dynamic colors (player & theme)", s.dynamicTheme) {
                        vm.updateSetting("dynamicTheme", "bool", it.toString())
                    }
                    SettingSwitch("Material You (Android 12+ system colors)", s.materialYouEnabled) {
                        vm.toggleMaterialYou(it)
                    }
                    Text("Accent Color Presets", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    val accents = listOf(
                        0x4285F4 to "Blue",
                        0xE53935 to "Crimson",
                        0x2E7D32 to "Emerald",
                        0xEF6C00 to "Amber",
                        0x8E24AA to "Violet",
                        0xD81B60 to "Rose",
                        0x00897B to "Teal",
                        0xE8B5A0 to "Warm Peach",
                        0x7986CB to "Indigo",
                    )
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        accents.forEach { (rgb, _) ->
                            val selected = !s.materialYouEnabled && (s.selectedThemeColor and 0x00FFFFFF) == rgb
                            Box(
                                modifier = Modifier
                                    .size(34.dp)
                                    .clip(CircleShape)
                                    .background(Color(0xFF000000 or rgb.toLong()))
                                    .border(
                                        width = if (selected) 3.dp else 1.dp,
                                        color = if (selected) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.outlineVariant,
                                        shape = CircleShape,
                                    )
                                    .clickable { vm.selectAccentColor(rgb) },
                            )
                        }
                    }
                    Text("Palette Style", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        listOf(
                            0 to "Tonal Spot",
                            1 to "Vibrant",
                            2 to "Expressive",
                            3 to "Rainbow",
                            4 to "Fruit Salad",
                            5 to "Monochrome",
                            6 to "Neutral",
                            7 to "Content",
                        ).forEach { (ord, label) ->
                            FilterChip(
                                selected = s.themePaletteStyle == ord,
                                onClick = { vm.updateSetting("themePaletteStyle", "i32", ord.toString()) },
                                label = { Text(label) },
                            )
                        }
                    }
                    OutlinedButton(
                        onClick = { vm.openOnboarding() },
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text("Redo Music Preferences Wizard")
                    }
                }
            }
        }
        if (selectedCategory == null || selectedCategory == "Player & Audio") {
            item(key = "set_audio") {
                SettingSection("Player & Audio") {
                    Text("Audio Quality", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf(0 to "Auto", 1 to "Low", 2 to "High").forEach { (q, lbl) ->
                            FilterChip(
                                selected = s.audioQuality == q,
                                onClick = { vm.updateSetting("audioQuality", "i32", q.toString()) },
                                label = { Text(lbl) },
                            )
                        }
                    }
                    SettingSwitch("Audio normalization", s.audioNormalization) {
                        vm.updateSetting("audioNormalization", "bool", it.toString())
                    }
                    SettingSwitch("Skip silence", s.skipSilence) {
                        vm.updateSetting("skipSilence", "bool", it.toString())
                    }
                    SettingSwitch("Hardware Equalizer / Boost", s.equalizerEnabled) {
                        vm.updateSetting("equalizerEnabled", "bool", it.toString())
                    }
                    Text("Audio Boost: +${"%.1f".format(s.audioBoostDb)} dB", style = MaterialTheme.typography.bodySmall)
                    Slider(
                        value = s.audioBoostDb,
                        onValueChange = { vm.updateSetting("audioBoostDb", "f32", it.toString()) },
                        valueRange = 0f..10f,
                    )
                }
            }
        }
        if (selectedCategory == null || selectedCategory == "Lyrics") {
            item(key = "set_lyrics") {
                SettingSection("Lyrics & Sync") {
                    SettingSwitch("Prefer word-synced lyrics", s.preferWordSyncedLyrics) {
                        vm.updateSetting("preferWordSyncedLyrics", "bool", it.toString())
                    }
                    SettingSwitch("Romanize lyrics automatically", s.lyricsRomanize) {
                        vm.updateSetting("lyricsRomanize", "bool", it.toString())
                    }
                }
            }
        }
        if (selectedCategory == null || selectedCategory == "Content & Privacy") {
            item(key = "set_content") {
                SettingSection("Content & Privacy") {
                    Text(
                        text = "Country: ${s.contentCountry.ifBlank { "US" }}" +
                            if (s.preferredGenres.isNotBlank()) " • Vibes: ${s.preferredGenres}" else "",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    SettingSwitch("Hide podcasts & news episodes", s.hidePodcasts) {
                        vm.updateSetting("hidePodcasts", "bool", it.toString())
                    }
                    SettingSwitch("SponsorBlock segment skipping", s.sponsorBlockEnabled) {
                        vm.updateSetting("sponsorBlockEnabled", "bool", it.toString())
                    }
                    SettingSwitch("Hide recent searches", s.hideRecentSearches) {
                        vm.updateSetting("hideRecentSearches", "bool", it.toString())
                    }
                }
            }
        }
        if (selectedCategory == null || selectedCategory == "Storage") {
            item(key = "set_maint") {
                SettingSection("Storage & Maintenance") {
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        OutlinedButton(onClick = { vm.runMaintenance("clearSongCache") }) {
                            Text("Clear song cache")
                        }
                        OutlinedButton(onClick = { vm.runMaintenance("clearHistory") }) {
                            Text("Clear history")
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SettingSection(title: String, content: @Composable () -> Unit) {
    Card(
        shape = RoundedCornerShape(22.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(title, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
            content()
        }
    }
}

@Composable
private fun SettingSwitch(label: String, checked: Boolean, onCheckedChange: (Boolean) -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().clickable { onCheckedChange(!checked) }.padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label, modifier = Modifier.weight(1f), style = MaterialTheme.typography.bodyMedium)
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}

@Composable
private fun EmptyHint(msg: String) {
    Text(
        text = msg,
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(24.dp),
    )
}
