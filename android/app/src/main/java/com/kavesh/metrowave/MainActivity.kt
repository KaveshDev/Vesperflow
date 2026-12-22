package com.kavesh.metrowave

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.QueueMusic
import androidx.compose.material.icons.automirrored.filled.TrendingUp
import androidx.compose.material.icons.filled.AccountCircle
import androidx.compose.material.icons.filled.BarChart
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.Explore
import androidx.compose.material.icons.filled.GraphicEq
import androidx.compose.material.icons.filled.Group
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.LibraryMusic
import androidx.compose.material.icons.filled.Menu
import androidx.compose.material.icons.filled.Mic
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalDrawerSheet
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationDrawerItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberDrawerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.kavesh.metrowave.bridge.WebLoginActivity
import com.kavesh.metrowave.model.SongItem
import com.kavesh.metrowave.model.YTItem
import com.kavesh.metrowave.ui.components.ArtworkThumb
import com.kavesh.metrowave.ui.components.PlaylistPickerDialog
import com.kavesh.metrowave.ui.screens.BrowseSectionListScreen
import com.kavesh.metrowave.ui.screens.DownloadsScreen
import com.kavesh.metrowave.ui.screens.FullPlayerOverlay
import com.kavesh.metrowave.ui.screens.HistoryScreen
import com.kavesh.metrowave.ui.screens.HomeScreen
import com.kavesh.metrowave.ui.screens.LibraryScreen
import com.kavesh.metrowave.ui.screens.ListenTogetherScreen
import com.kavesh.metrowave.ui.screens.MiniPlayerBar
import com.kavesh.metrowave.ui.screens.OnboardingScreen
import com.kavesh.metrowave.ui.screens.RecognitionScreen
import com.kavesh.metrowave.ui.screens.SearchScreen
import com.kavesh.metrowave.ui.screens.SettingsScreen
import com.kavesh.metrowave.ui.screens.SongCollectionDetailScreen
import com.kavesh.metrowave.ui.screens.StatisticsScreen
import com.kavesh.metrowave.ui.theme.MetrowaveTheme
import com.kavesh.metrowave.viewmodel.AutoPlaylistKind
import com.kavesh.metrowave.viewmodel.MetrowaveUiState
import com.kavesh.metrowave.viewmodel.MetrowaveViewModel
import com.kavesh.metrowave.viewmodel.NavDest
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    private val vm: MetrowaveViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            val state by vm.ui.collectAsStateWithLifecycle()
            MetrowaveTheme(scheme = state.scheme) {
                MetrowaveRoot(state = state, vm = vm)
            }
        }
    }
}

/**
 * 1:1 port of Metrolist's FloatingNavigationBar: pill bar for Home & Library + detached circular Search button.
 * No Explore tab (matching metrolistgroup/metrolist).
 */
@Composable
private fun MetrolistFloatingNavBar(
    currentDest: NavDest,
    onSelect: (NavDest) -> Unit,
    searchQuery: String,
    modifier: Modifier = Modifier,
) {
    val pillItems = listOf(
        Triple(NavDest.Home, "Home", Icons.Default.Home),
        Triple(NavDest.Library, "Library", Icons.Default.LibraryMusic),
    )
    val searchSelected = currentDest is NavDest.Search

    Row(
        modifier = modifier
            .padding(horizontal = 16.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Surface(
            modifier = Modifier.height(64.dp),
            shape = CircleShape,
            color = MaterialTheme.colorScheme.surfaceContainer,
            contentColor = MaterialTheme.colorScheme.onSurface,
            shadowElevation = 6.dp,
            tonalElevation = 3.dp,
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                pillItems.forEach { (dest, label, icon) ->
                    val selected = currentDest::class == dest::class
                    val indicator by animateColorAsState(
                        if (selected) MaterialTheme.colorScheme.secondaryContainer
                        else MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0f),
                        label = "floatingItemIndicator",
                    )
                    val contentColor by animateColorAsState(
                        if (selected) MaterialTheme.colorScheme.onSecondaryContainer
                        else MaterialTheme.colorScheme.onSurfaceVariant,
                        label = "floatingItemContent",
                    )
                    Row(
                        modifier = Modifier
                            .height(48.dp)
                            .clip(CircleShape)
                            .background(indicator)
                            .selectable(
                                selected = selected,
                                onClick = { onSelect(dest) },
                                role = Role.Tab,
                                interactionSource = remember { MutableInteractionSource() },
                                indication = null,
                            )
                            .padding(horizontal = 18.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.Center,
                    ) {
                        AnimatedVisibility(
                            visible = selected,
                            enter = fadeIn() + expandHorizontally(spring(dampingRatio = 0.9f, stiffness = 700f)),
                            exit = fadeOut() + shrinkHorizontally(spring(dampingRatio = 0.9f, stiffness = 700f)),
                        ) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Icon(imageVector = icon, contentDescription = null, tint = contentColor)
                                Spacer(Modifier.width(8.dp))
                            }
                        }
                        Text(
                            text = label,
                            color = contentColor,
                            style = MaterialTheme.typography.labelLarge,
                            fontWeight = FontWeight.Medium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
        }

        val searchContainer by animateColorAsState(
            if (searchSelected) MaterialTheme.colorScheme.secondaryContainer
            else MaterialTheme.colorScheme.surfaceContainer,
            label = "floatingSearchContainer",
        )
        val searchContent by animateColorAsState(
            if (searchSelected) MaterialTheme.colorScheme.onSecondaryContainer
            else MaterialTheme.colorScheme.onSurface,
            label = "floatingSearchContent",
        )
        Surface(
            onClick = { onSelect(NavDest.Search(searchQuery)) },
            modifier = Modifier.size(64.dp),
            shape = CircleShape,
            color = searchContainer,
            contentColor = searchContent,
            shadowElevation = 6.dp,
            tonalElevation = 3.dp,
        ) {
            Box(contentAlignment = Alignment.Center, modifier = Modifier.fillMaxSize()) {
                Icon(
                    imageVector = Icons.Default.Search,
                    contentDescription = "Search",
                )
            }
        }
    }
}

@Composable
private fun MetrowaveRoot(state: MetrowaveUiState, vm: MetrowaveViewModel) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val drawerState = rememberDrawerState(DrawerValue.Closed)
    val scope = rememberCoroutineScope()
    val snackbarHostState = remember { SnackbarHostState() }
    var playlistPickerSong by remember { mutableStateOf<SongItem?>(null) }

    DisposableEffect(lifecycleOwner) {
        val observer = LifecycleEventObserver { _, ev ->
            if (ev == Lifecycle.Event.ON_START) vm.onForegroundChanged(true)
            else if (ev == Lifecycle.Event.ON_STOP) vm.onForegroundChanged(false)
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }

    val notifLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { }

    LaunchedEffect(Unit) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val granted = ContextCompat.checkSelfPermission(
                context,
                Manifest.permission.POST_NOTIFICATIONS,
            ) == PackageManager.PERMISSION_GRANTED
            if (!granted) {
                notifLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
            }
        }
    }

    val micLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (granted) vm.recognizeFromMicrophone()
    }

    val loginLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { res ->
        val data = res.data
        if (res.resultCode == android.app.Activity.RESULT_OK && data != null) {
            vm.syncLoginCookies(
                data.getStringExtra(WebLoginActivity.EXTRA_COOKIE_HEADER).orEmpty(),
                data.getStringExtra(WebLoginActivity.EXTRA_VISITOR_DATA).orEmpty(),
                data.getStringExtra(WebLoginActivity.EXTRA_DATA_SYNC_ID).orEmpty(),
                data.getStringExtra(WebLoginActivity.EXTRA_AUTH_USER) ?: "0",
            )
        }
    }

    LaunchedEffect(state.statusBanner) {
        val msg = state.statusBanner
        if (!msg.isNullOrBlank()) {
            snackbarHostState.showSnackbar(vm.sanitizeBannerMessage(msg))
            vm.dismissBanner()
        }
    }

    BackHandler(enabled = state.playerSheetOpen || state.canGoBack || drawerState.isOpen) {
        if (drawerState.isOpen) {
            scope.launch { drawerState.close() }
        } else {
            vm.navigateBack()
        }
    }

    val openLogin = {
        loginLauncher.launch(Intent(context, WebLoginActivity::class.java))
    }
    val triggerRecognition = {
        val granted = ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.RECORD_AUDIO,
        ) == PackageManager.PERMISSION_GRANTED
        if (granted) vm.recognizeFromMicrophone()
        else micLauncher.launch(Manifest.permission.RECORD_AUDIO)
    }

    if (!state.initialized) {
        Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    CircularProgressIndicator()
                    Spacer(Modifier.height(12.dp))
                    Text("Starting Metrowave engine...")
                }
            }
        }
        return
    }

    if (state.initError != null) {
        Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
            Box(Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
                Text("Failed to initialize Metrowave: ${state.initError}", color = MaterialTheme.colorScheme.error)
            }
        }
        return
    }

    if (!state.settings.onboardingCompleted || state.showOnboarding) {
        OnboardingScreen(state = state, vm = vm)
        return
    }

    val currentTrack = state.queue.entries.getOrNull(state.queue.currentIndex)?.song

    Box(modifier = Modifier.fillMaxSize()) {
        ModalNavigationDrawer(
            drawerState = drawerState,
            drawerContent = {
                ModalDrawerSheet(
                    drawerContainerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                    modifier = Modifier.width(290.dp),
                ) {
                    Column(
                        modifier = Modifier
                            .verticalScroll(rememberScrollState())
                            .padding(vertical = 12.dp),
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 20.dp, vertical = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(
                                Icons.Default.GraphicEq,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.primary,
                                modifier = Modifier.size(28.dp),
                            )
                            Spacer(Modifier.width(10.dp))
                            Text("Metrowave", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
                        }
                        HorizontalDivider(Modifier.padding(vertical = 6.dp))
                        val navItems = listOf(
                            Triple(NavDest.Home, "Home", Icons.Default.Home),
                            Triple(NavDest.Library, "Library", Icons.Default.LibraryMusic),
                            Triple(NavDest.History, "History", Icons.Default.History),
                            Triple(NavDest.Statistics, "Statistics", Icons.Default.BarChart),
                            Triple(NavDest.ListenTogether, "Listen Together", Icons.Default.Group),
                        )
                        navItems.forEach { (dest, label, icon) ->
                            NavigationDrawerItem(
                                label = { Text(label) },
                                selected = state.dest == dest,
                                icon = { Icon(icon, contentDescription = null) },
                                onClick = {
                                    vm.navigate(dest)
                                    scope.launch { drawerState.close() }
                                },
                                modifier = Modifier.padding(horizontal = 12.dp),
                            )
                        }
                        HorizontalDivider(Modifier.padding(vertical = 6.dp))
                        listOf(
                            Triple(NavDest.Charts, "Charts", Icons.AutoMirrored.Filled.TrendingUp),
                            Triple(NavDest.Downloads, "Downloads", Icons.Default.Download),
                            Triple(NavDest.Settings, "Settings", Icons.Default.Settings),
                        ).forEach { (dest, label, icon) ->
                            NavigationDrawerItem(
                                label = { Text(label) },
                                selected = state.dest == dest,
                                icon = { Icon(icon, contentDescription = null) },
                                onClick = {
                                    vm.navigate(dest)
                                    scope.launch { drawerState.close() }
                                },
                                modifier = Modifier.padding(horizontal = 12.dp),
                            )
                        }
                        if (state.libraryData.playlists.isNotEmpty()) {
                            HorizontalDivider(Modifier.padding(vertical = 8.dp))
                            Text(
                                "Playlists",
                                style = MaterialTheme.typography.labelLarge,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.padding(horizontal = 24.dp, vertical = 6.dp),
                            )
                            state.libraryData.playlists.forEach { pl ->
                                val d = NavDest.LocalPlaylist(pl.id, pl.name)
                                NavigationDrawerItem(
                                    label = { Text(pl.name, maxLines = 1, overflow = TextOverflow.Ellipsis) },
                                    selected = state.dest == d,
                                    icon = { Icon(Icons.AutoMirrored.Filled.QueueMusic, contentDescription = null) },
                                    onClick = {
                                        vm.navigate(d)
                                        scope.launch { drawerState.close() }
                                    },
                                    modifier = Modifier.padding(horizontal = 12.dp),
                                )
                            }
                        }
                    }
                }
            },
        ) {
            Scaffold(
                containerColor = MaterialTheme.colorScheme.background,
                snackbarHost = {
                    SnackbarHost(
                        hostState = snackbarHostState,
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                    ) { data ->
                        Snackbar(
                            shape = RoundedCornerShape(14.dp),
                            containerColor = MaterialTheme.colorScheme.inverseSurface,
                            contentColor = MaterialTheme.colorScheme.inverseOnSurface,
                        ) {
                            Text(
                                text = data.visuals.message,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                },
                topBar = {
                    if (state.dest != NavDest.Recognition) {
                    TopAppBar(
                        colors = TopAppBarDefaults.topAppBarColors(
                            containerColor = MaterialTheme.colorScheme.background,
                        ),
                        navigationIcon = {
                            if (state.canGoBack) {
                                IconButton(onClick = { vm.navigateBack() }) {
                                    Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                                }
                            } else {
                                IconButton(onClick = { scope.launch { drawerState.open() } }) {
                                    Icon(Icons.Default.Menu, contentDescription = "Open menu")
                                }
                            }
                        },
                        title = {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier.clickable { scope.launch { drawerState.open() } },
                            ) {
                                Icon(
                                    Icons.Default.GraphicEq,
                                    contentDescription = null,
                                    tint = MaterialTheme.colorScheme.primary,
                                )
                                Spacer(Modifier.width(8.dp))
                                Text("Metrowave", fontWeight = FontWeight.SemiBold, maxLines = 1)
                            }
                        },
                        actions = {
                            IconButton(onClick = { vm.navigate(NavDest.Search(state.searchQuery)) }) {
                                Icon(Icons.Default.Search, contentDescription = "Search")
                            }
                            IconButton(onClick = { vm.navigate(NavDest.Recognition) }) {
                                if (state.recognizing) {
                                    CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp)
                                } else {
                                    Icon(Icons.Default.Mic, contentDescription = "Recognize song")
                                }
                            }
                            IconButton(onClick = openLogin) {
                                Icon(
                                    Icons.Default.AccountCircle,
                                    contentDescription = "Account",
                                    tint = if (state.settings.signedIn) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            IconButton(onClick = { vm.navigate(NavDest.Settings) }) {
                                Icon(Icons.Default.Settings, contentDescription = "Settings")
                            }
                        },
                    )
                    }
                },
                bottomBar = {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .navigationBarsPadding(),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        AnimatedVisibility(
                            visible = currentTrack != null,
                            enter = slideInVertically(
                                spring(dampingRatio = 0.9f, stiffness = 700f),
                            ) { it } + fadeIn(tween(180)),
                            exit = slideOutVertically(
                                spring(dampingRatio = 0.9f, stiffness = 700f),
                            ) { it } + fadeOut(tween(150)),
                        ) {
                            if (currentTrack != null) {
                                MiniPlayerBar(
                                    song = currentTrack,
                                    state = state,
                                    onOpenSheet = { vm.setPlayerSheetOpen(true) },
                                    onTogglePlayPause = { vm.togglePlayPause() },
                                    onSkipNext = { vm.skipNext() },
                                    onSkipPrevious = { vm.skipPrevious() },
                                    modifier = Modifier.padding(bottom = 8.dp),
                                )
                            }
                        }
                        if (state.dest != NavDest.Recognition) {
                            MetrolistFloatingNavBar(
                                currentDest = state.dest,
                                onSelect = { dest -> vm.navigate(dest) },
                                searchQuery = state.searchQuery,
                            )
                        }
                    }
                },
            ) { innerPadding ->
                AnimatedContent(
                    targetState = state.dest,
                    transitionSpec = {
                        (fadeIn(tween(200, easing = FastOutSlowInEasing)) +
                            scaleIn(initialScale = 0.985f, animationSpec = tween(200, easing = FastOutSlowInEasing)) +
                            slideInVertically(tween(200, easing = FastOutSlowInEasing)) { it / 24 })
                            .togetherWith(fadeOut(tween(130)))
                    },
                    label = "screenTransition",
                    modifier = Modifier.fillMaxSize().padding(innerPadding),
                ) { dest ->
                    when (dest) {
                        NavDest.Home, NavDest.Explore -> HomeScreen(state, vm) { playlistPickerSong = it }
                        NavDest.Charts -> BrowseSectionListScreen(
                            title = "Charts",
                            page = state.chartsPage,
                            loading = state.detailLoading,
                            error = state.detailError,
                            vm = vm,
                            onRefresh = { vm.loadCharts() },
                            onAddToPlaylist = { playlistPickerSong = it },
                        )
                        is NavDest.Browse -> BrowseSectionListScreen(
                            title = dest.title,
                            page = state.browsePage,
                            loading = state.detailLoading,
                            error = state.detailError,
                            vm = vm,
                            onRefresh = { vm.loadBrowse(dest.id, dest.params) },
                            onLoadMore = { tok -> vm.loadBrowse(dest.id, dest.params, tok) },
                            onAddToPlaylist = { playlistPickerSong = it },
                        )
                        NavDest.Library -> LibraryScreen(state, vm) { playlistPickerSong = it }
                        NavDest.History -> HistoryScreen(state, vm) { playlistPickerSong = it }
                        NavDest.Statistics -> StatisticsScreen(state, vm)
                        NavDest.Downloads -> DownloadsScreen(state, vm)
                        NavDest.ListenTogether -> ListenTogetherScreen(state, vm)
                        NavDest.Recognition -> RecognitionScreen(state, vm, onTriggerRecognize = triggerRecognition)
                        NavDest.Settings -> SettingsScreen(state, vm, onOpenLogin = openLogin)
                        is NavDest.Search -> SearchScreen(state, vm) { playlistPickerSong = it }
                        is NavDest.Album -> SongCollectionDetailScreen(
                            title = state.albumPage?.album?.title ?: dest.title,
                            subtitle = state.albumPage?.album?.displayArtists(),
                            artworkUrl = state.albumPage?.album?.thumbnail,
                            songs = state.albumPage?.songs.orEmpty(),
                            loading = state.detailLoading,
                            vm = vm,
                            state = state,
                            onAddToPlaylist = { playlistPickerSong = it },
                        )
                        is NavDest.Artist -> BrowseSectionListScreen(
                            title = dest.name,
                            page = state.artistPage?.page,
                            loading = state.detailLoading,
                            error = state.detailError,
                            vm = vm,
                            onRefresh = { vm.navigate(dest, pushBackStack = false) },
                            onAddToPlaylist = { playlistPickerSong = it },
                        )
                        is NavDest.Playlist -> {
                            val pSongs = state.playlistPage?.page?.sections
                                ?.flatMap { it.items }
                                ?.filterIsInstance<YTItem.Song>()
                                ?.map { it.toSongItem() }
                                .orEmpty()
                            SongCollectionDetailScreen(
                                title = state.playlistPage?.playlist?.title ?: dest.title,
                                subtitle = state.playlistPage?.playlist?.author ?: state.playlistPage?.playlist?.songCount,
                                artworkUrl = state.playlistPage?.playlist?.thumbnail,
                                songs = pSongs,
                                loading = state.detailLoading,
                                vm = vm,
                                state = state,
                                onAddToPlaylist = { playlistPickerSong = it },
                            )
                        }
                        is NavDest.LocalPlaylist -> SongCollectionDetailScreen(
                            title = dest.name,
                            subtitle = "${state.localPlaylistSongs.size} songs",
                            artworkUrl = state.localPlaylistSongs.firstOrNull()?.item?.thumbnail,
                            songs = state.localPlaylistSongs.map { it.item },
                            loading = state.detailLoading,
                            vm = vm,
                            state = state,
                            onAddToPlaylist = { playlistPickerSong = it },
                        )
                        is NavDest.AutoPlaylist -> {
                            val songs = when (dest.kind) {
                                AutoPlaylistKind.Liked -> state.libraryData.likedSongs.map { it.item }
                                AutoPlaylistKind.Downloaded -> state.libraryData.downloadedSongs.map { it.item }
                            }
                            SongCollectionDetailScreen(
                                title = dest.kind.title,
                                subtitle = "${songs.size} songs",
                                artworkUrl = songs.firstOrNull()?.thumbnail,
                                songs = songs,
                                loading = false,
                                vm = vm,
                                state = state,
                                onAddToPlaylist = { playlistPickerSong = it },
                            )
                        }
                    }
                }
            }
        }

        AnimatedVisibility(
            visible = state.playerSheetOpen && currentTrack != null,
            enter = slideInVertically(tween(260, easing = FastOutSlowInEasing)) { it / 2 } + fadeIn(tween(200)),
            exit = slideOutVertically(tween(220, easing = FastOutSlowInEasing)) { it / 2 } + fadeOut(tween(180)),
        ) {
            if (currentTrack != null) {
                FullPlayerOverlay(
                    song = currentTrack,
                    state = state,
                    vm = vm,
                    onAddToPlaylist = { playlistPickerSong = it },
                )
            }
        }
    }

    val pickerTarget = playlistPickerSong
    if (pickerTarget != null) {
        PlaylistPickerDialog(
            playlists = state.libraryData.playlists,
            onSelect = { pl ->
                vm.addSongToPlaylist(pl.id, pickerTarget)
                playlistPickerSong = null
            },
            onDismiss = { playlistPickerSong = null },
        )
    }

    val match = state.recognitionResult
    if (match != null) {
        AlertDialog(
            onDismissRequest = { vm.dismissRecognition() },
            title = { Text("Song Identified") },
            text = {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    ArtworkThumb(url = match.coverArtUrl, contentDescription = match.title, modifier = Modifier.size(64.dp))
                    Spacer(Modifier.width(12.dp))
                    Column {
                        Text(match.title, fontWeight = FontWeight.Bold)
                        Text(match.artist, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            },
            confirmButton = {
                Button(onClick = {
                    val vid = match.youtubeVideoId
                    vm.dismissRecognition()
                    if (!vid.isNullOrBlank()) {
                        vm.playSongList(
                            listOf(
                                SongItem(
                                    id = vid,
                                    title = match.title,
                                    thumbnail = match.coverArtUrl,
                                    artists = listOf(com.kavesh.metrowave.model.ArtistTiny(name = match.artist)),
                                ),
                            ),
                            0,
                            "Song Recognition",
                        )
                    } else {
                        vm.submitSearch("${match.title} ${match.artist}")
                    }
                }) { Text("Play / Search") }
            },
            dismissButton = {
                TextButton(onClick = { vm.dismissRecognition() }) { Text("Close") }
            },
        )
    }
}
