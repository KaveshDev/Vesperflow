package com.kavesh.metrowave.ui.screens

import android.content.Intent
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.PlaylistAdd
import androidx.compose.material.icons.automirrored.filled.QueueMusic
import androidx.compose.material.icons.filled.Bedtime
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.Equalizer
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.FileUpload
import androidx.compose.material.icons.filled.Fullscreen
import androidx.compose.material.icons.filled.FullscreenExit
import androidx.compose.material.icons.filled.Headphones
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material.icons.filled.LibraryAdd
import androidx.compose.material.icons.filled.Lyrics
import androidx.compose.material.icons.filled.MoreHoriz
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Repeat
import androidx.compose.material.icons.filled.RepeatOne
import androidx.compose.material.icons.filled.Share
import androidx.compose.material.icons.filled.Shuffle
import androidx.compose.material.icons.filled.SkipNext
import androidx.compose.material.icons.filled.SkipPrevious
import androidx.compose.material.icons.filled.SmartDisplay
import androidx.compose.material.icons.filled.Translate
import androidx.compose.material.icons.outlined.FavoriteBorder
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kavesh.metrowave.model.SongItem
import com.kavesh.metrowave.ui.components.ArtworkThumb
import com.kavesh.metrowave.ui.components.MetrolistLyricsView
import com.kavesh.metrowave.ui.components.formatDurationMs
import com.kavesh.metrowave.viewmodel.MetrowaveUiState
import com.kavesh.metrowave.viewmodel.MetrowaveViewModel
import kotlinx.coroutines.launch

/**
 * 1:1 Metrolist Expressive Pill Mini-Player (circular artwork with progress arc + Prev / Play / Next).
 */
@Composable
fun MiniPlayerBar(
    song: SongItem,
    state: MetrowaveUiState,
    onOpenSheet: () -> Unit,
    onTogglePlayPause: () -> Unit,
    onSkipNext: () -> Unit,
    onSkipPrevious: () -> Unit = {},
    modifier: Modifier = Modifier,
) {
    val progress = if (state.durationMs > 0L) {
        (state.positionMs.toFloat() / state.durationMs.toFloat()).coerceIn(0f, 1f)
    } else 0f
    val scope = rememberCoroutineScope()
    val dragX = remember { Animatable(0f) }
    val swipeThresholdPx = with(LocalDensity.current) { 72.dp.toPx() }
    val primary = MaterialTheme.colorScheme.primary
    val onPrimary = MaterialTheme.colorScheme.onPrimary
    val pillBg = lerp(MaterialTheme.colorScheme.surfaceContainerHigh, primary, 0.16f)
    val trackBg = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.16f)
    val smallBtnBg = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.12f)

    Surface(
        shape = RoundedCornerShape(36.dp),
        tonalElevation = 6.dp,
        shadowElevation = 8.dp,
        color = pillBg,
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp)
            .height(72.dp)
            .graphicsLayer { translationX = dragX.value }
            .pointerInput(state.queue.canNext, state.queue.canPrevious) {
                detectHorizontalDragGestures(
                    onDragEnd = {
                        val dx = dragX.value
                        if (dx < -swipeThresholdPx && state.queue.canNext) onSkipNext()
                        else if (dx > swipeThresholdPx && state.queue.canPrevious) onSkipPrevious()
                        scope.launch {
                            dragX.animateTo(
                                0f,
                                spring(dampingRatio = Spring.DampingRatioMediumBouncy, stiffness = Spring.StiffnessLow),
                            )
                        }
                    },
                    onDragCancel = { scope.launch { dragX.animateTo(0f) } },
                    onHorizontalDrag = { change, amount ->
                        change.consume()
                        scope.launch { dragX.snapTo((dragX.value + amount).coerceIn(-180f, 180f)) }
                    },
                )
            }
            .clickable(onClick = onOpenSheet),
    ) {
        Row(
            modifier = Modifier
                .fillMaxSize()
                .padding(start = 10.dp, end = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier.size(52.dp),
                contentAlignment = Alignment.Center,
            ) {
                Canvas(modifier = Modifier.fillMaxSize()) {
                    val stroke = Stroke(width = 3.dp.toPx(), cap = StrokeCap.Round)
                    drawArc(
                        color = trackBg,
                        startAngle = -90f,
                        sweepAngle = 360f,
                        useCenter = false,
                        style = stroke,
                    )
                    drawArc(
                        color = primary,
                        startAngle = -90f,
                        sweepAngle = progress * 360f,
                        useCenter = false,
                        style = stroke,
                    )
                }
                ArtworkThumb(
                    url = song.thumbnail,
                    contentDescription = song.displayTitle(),
                    modifier = Modifier.size(42.dp).clip(CircleShape),
                )
            }
            Spacer(Modifier.width(12.dp))
            Column(Modifier.weight(1f)) {
                Text(
                    song.displayTitle(),
                    style = MaterialTheme.typography.titleSmall,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    song.displayArtists(),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Spacer(Modifier.width(8.dp))
            Row(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Surface(
                    onClick = onSkipPrevious,
                    enabled = state.queue.canPrevious,
                    shape = CircleShape,
                    color = smallBtnBg,
                    modifier = Modifier.size(38.dp),
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            Icons.Default.SkipPrevious,
                            contentDescription = "Previous",
                            modifier = Modifier.size(20.dp),
                        )
                    }
                }
                Surface(
                    onClick = onTogglePlayPause,
                    shape = CircleShape,
                    color = primary,
                    contentColor = onPrimary,
                    modifier = Modifier.size(42.dp),
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        if (state.isBuffering) {
                            CircularProgressIndicator(
                                modifier = Modifier.size(20.dp),
                                strokeWidth = 2.dp,
                                color = onPrimary,
                            )
                        } else {
                            AnimatedContent(
                                targetState = state.isPlaying,
                                transitionSpec = { fadeIn(tween(140)).togetherWith(fadeOut(tween(110))) },
                                label = "miniPlayIcon",
                            ) { playing ->
                                Icon(
                                    if (playing) Icons.Default.Pause else Icons.Default.PlayArrow,
                                    contentDescription = "Play or pause",
                                    modifier = Modifier.size(22.dp),
                                )
                            }
                        }
                    }
                }
                Surface(
                    onClick = onSkipNext,
                    enabled = state.queue.canNext,
                    shape = CircleShape,
                    color = smallBtnBg,
                    modifier = Modifier.size(38.dp),
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            Icons.Default.SkipNext,
                            contentDescription = "Next",
                            modifier = Modifier.size(20.dp),
                        )
                    }
                }
            }
        }
    }
}

/**
 * 1:1 Metrolist Full Sound Player (Artwork, Centered Lyrics, Queue & EQ) — zero top TabRow.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FullPlayerOverlay(
    song: SongItem,
    state: MetrowaveUiState,
    vm: MetrowaveViewModel,
    onAddToPlaylist: (SongItem) -> Unit,
) {
    val context = LocalContext.current
    var showSleepDialog by remember { mutableStateOf(false) }
    var showMoreSheet by remember { mutableStateOf(false) }
    var lyricsFullscreen by remember { mutableStateOf(false) }
    var showLyricsMenu by remember { mutableStateOf(false) }
    var videoMode by remember { mutableStateOf(false) }
    var dragging by remember { mutableStateOf(false) }
    var dragPos by remember { mutableFloatStateOf(0f) }

    val primary = MaterialTheme.colorScheme.primary
    val topBg = lerp(Color(0xFF281D18), primary, 0.30f)
    val midBg = lerp(Color(0xFF1A1310), primary, 0.16f)
    val botBg = lerp(Color(0xFF120D0B), primary, 0.08f)
    val pillTranslucent = Color.White.copy(alpha = 0.14f)
    val contentWhite = Color.White
    val contentMuted = Color.White.copy(alpha = 0.72f)
    val isLiked = state.likedIds.contains(song.id)
    val isDownloading = state.downloadingIds.contains(song.id)
    val isDownloaded = state.libraryData.downloadedSongs.any { it.item.id == song.id }

    val shareSong = {
        val shareIntent = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(
                Intent.EXTRA_TEXT,
                "${song.displayTitle()} — ${song.displayArtists()}\nhttps://music.youtube.com/watch?v=${song.id}",
            )
        }
        context.startActivity(Intent.createChooser(shareIntent, "Share song"))
    }

    val dur = state.durationMs.coerceAtLeast(1L).toFloat()
    val shownPos = if (dragging) dragPos else state.positionMs.toFloat().coerceIn(0f, dur)

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Brush.verticalGradient(listOf(topBg, midBg, botBg)))
            .statusBarsPadding()
            .navigationBarsPadding(),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 20.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            if (state.playerTabIndex == 0 || state.playerTabIndex == 2 || state.playerTabIndex == 3) {
                // Top bar matching Metrolist Photo 1: chevron circle | Audio/Video connected pill | Equalizer circle
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = 12.dp, bottom = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Surface(
                        onClick = { vm.setPlayerSheetOpen(false) },
                        shape = CircleShape,
                        color = pillTranslucent,
                        contentColor = contentWhite,
                        modifier = Modifier.size(42.dp),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(Icons.Default.KeyboardArrowDown, contentDescription = "Minimize player")
                        }
                    }

                    // Connected Audio / Video toggle pill
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(2.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Surface(
                            onClick = { videoMode = false },
                            shape = RoundedCornerShape(topStart = 22.dp, bottomStart = 22.dp, topEnd = 6.dp, bottomEnd = 6.dp),
                            color = if (!videoMode) contentWhite else pillTranslucent,
                            contentColor = if (!videoMode) Color(0xFF1A1310) else contentWhite,
                            modifier = Modifier.size(width = 52.dp, height = 40.dp),
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(Icons.Default.Headphones, contentDescription = "Audio mode", modifier = Modifier.size(20.dp))
                            }
                        }
                        Surface(
                            onClick = {
                                videoMode = true
                                vm.setPlayerTab(0)
                            },
                            shape = RoundedCornerShape(topStart = 6.dp, bottomStart = 6.dp, topEnd = 22.dp, bottomEnd = 22.dp),
                            color = if (videoMode) contentWhite else pillTranslucent,
                            contentColor = if (videoMode) Color(0xFF1A1310) else contentWhite,
                            modifier = Modifier.size(width = 52.dp, height = 40.dp),
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(Icons.Default.SmartDisplay, contentDescription = "Video mode", modifier = Modifier.size(20.dp))
                            }
                        }
                    }

                    Surface(
                        onClick = { vm.setPlayerTab(if (state.playerTabIndex == 3) 0 else 3) },
                        shape = CircleShape,
                        color = if (state.playerTabIndex == 3) contentWhite else pillTranslucent,
                        contentColor = if (state.playerTabIndex == 3) Color(0xFF1A1310) else contentWhite,
                        modifier = Modifier.size(42.dp),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(Icons.Default.Equalizer, contentDescription = "Equalizer", modifier = Modifier.size(20.dp))
                        }
                    }
                }
            } else {
                Spacer(Modifier.height(8.dp))
            }

            // Main content area: Artwork / Lyrics / Queue / EQ
            AnimatedContent(
                targetState = state.playerTabIndex,
                transitionSpec = {
                    fadeIn(tween(200, easing = FastOutSlowInEasing))
                        .togetherWith(fadeOut(tween(140)))
                },
                label = "playerBodyTransition",
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth(),
            ) { tabIdx ->
                when (tabIdx) {
                    1 -> LyricsTab(
                        state = state,
                        vm = vm,
                        modifier = Modifier.fillMaxSize(),
                    )
                    2 -> QueueTab(state = state, vm = vm)
                    3 -> EqualizerTab(state = state, vm = vm)
                    else -> {
                        val artScale by animateFloatAsState(
                            targetValue = if (state.isPlaying) 1f else 0.93f,
                            animationSpec = spring(
                                dampingRatio = Spring.DampingRatioMediumBouncy,
                                stiffness = Spring.StiffnessLow,
                            ),
                            label = "playerArtScale",
                        )
                        val scope = rememberCoroutineScope()
                        val artDragX = remember { Animatable(0f) }
                        val thresholdPx = with(LocalDensity.current) { 90.dp.toPx() }
                        Box(
                            modifier = Modifier.fillMaxSize(),
                            contentAlignment = Alignment.Center,
                        ) {
                            ArtworkThumb(
                                url = song.thumbnail,
                                contentDescription = song.displayTitle(),
                                targetPx = 1200,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .aspectRatio(1f)
                                    .graphicsLayer {
                                        scaleX = artScale
                                        scaleY = artScale
                                        translationX = artDragX.value
                                    }
                                    .pointerInput(state.queue.canNext, state.queue.canPrevious) {
                                        detectHorizontalDragGestures(
                                            onDragEnd = {
                                                val dx = artDragX.value
                                                if (dx < -thresholdPx && state.queue.canNext) vm.skipNext()
                                                else if (dx > thresholdPx && state.queue.canPrevious) vm.skipPrevious()
                                                scope.launch {
                                                    artDragX.animateTo(
                                                        0f,
                                                        spring(dampingRatio = Spring.DampingRatioMediumBouncy, stiffness = Spring.StiffnessLow),
                                                    )
                                                }
                                            },
                                            onDragCancel = { scope.launch { artDragX.animateTo(0f) } },
                                            onHorizontalDrag = { change, amount ->
                                                change.consume()
                                                scope.launch {
                                                    artDragX.snapTo((artDragX.value + amount).coerceIn(-220f, 220f))
                                                }
                                            },
                                        )
                                    }
                                    .shadow(20.dp, RoundedCornerShape(16.dp))
                                    .clip(RoundedCornerShape(16.dp)),
                            )
                        }
                    }
                }
            }

            if (!lyricsFullscreen || state.playerTabIndex != 1) {
                Spacer(Modifier.height(10.dp))

                // Metadata Row: Full (Photo 1) vs Compact with thumb (Photo 2)
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (state.playerTabIndex == 1) {
                        ArtworkThumb(
                            url = song.thumbnail,
                            contentDescription = song.displayTitle(),
                            modifier = Modifier
                                .size(48.dp)
                                .clip(RoundedCornerShape(8.dp)),
                        )
                        Spacer(Modifier.width(12.dp))
                    }
                    Column(Modifier.weight(1f)) {
                        Text(
                            text = song.displayTitle(),
                            style = if (state.playerTabIndex == 1) MaterialTheme.typography.titleMedium else MaterialTheme.typography.headlineSmall,
                            fontWeight = FontWeight.Bold,
                            color = contentWhite,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = song.displayArtists(),
                            style = if (state.playerTabIndex == 1) MaterialTheme.typography.bodyMedium else MaterialTheme.typography.bodyLarge,
                            color = contentMuted,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    Spacer(Modifier.width(10.dp))

                    // Connected pill pair on right (Share | Heart in Photo 1; Fullscreen | ... in Photo 2)
                    if (state.playerTabIndex == 1) {
                        Row(horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                            Surface(
                                onClick = { lyricsFullscreen = !lyricsFullscreen },
                                shape = RoundedCornerShape(topStart = 20.dp, bottomStart = 20.dp, topEnd = 6.dp, bottomEnd = 6.dp),
                                color = pillTranslucent,
                                contentColor = contentWhite,
                                modifier = Modifier.size(width = 44.dp, height = 40.dp),
                            ) {
                                Box(contentAlignment = Alignment.Center) {
                                    Icon(
                                        if (lyricsFullscreen) Icons.Default.FullscreenExit else Icons.Default.Fullscreen,
                                        contentDescription = "Fullscreen lyrics",
                                        modifier = Modifier.size(20.dp),
                                    )
                                }
                            }
                            Box {
                                Surface(
                                    onClick = { showLyricsMenu = true },
                                    shape = RoundedCornerShape(topStart = 6.dp, bottomStart = 6.dp, topEnd = 20.dp, bottomEnd = 20.dp),
                                    color = pillTranslucent,
                                    contentColor = contentWhite,
                                    modifier = Modifier.size(width = 44.dp, height = 40.dp),
                                ) {
                                    Box(contentAlignment = Alignment.Center) {
                                        Icon(Icons.Default.MoreHoriz, contentDescription = "Lyrics options", modifier = Modifier.size(20.dp))
                                    }
                                }
                                DropdownMenu(
                                    expanded = showLyricsMenu,
                                    onDismissRequest = { showLyricsMenu = false },
                                ) {
                                    DropdownMenuItem(
                                        text = { Text("Translate lyrics") },
                                        leadingIcon = { Icon(Icons.Default.Translate, contentDescription = null) },
                                        onClick = {
                                            showLyricsMenu = false
                                            vm.translateCurrentLyrics()
                                        },
                                    )
                                    DropdownMenuItem(
                                        text = { Text("Refresh lyrics") },
                                        leadingIcon = { Icon(Icons.Default.Refresh, contentDescription = null) },
                                        onClick = {
                                            showLyricsMenu = false
                                            vm.fetchLyricsForCurrent(true)
                                        },
                                    )
                                }
                            }
                        }
                    } else {
                        Row(horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                            Surface(
                                onClick = shareSong,
                                shape = RoundedCornerShape(topStart = 20.dp, bottomStart = 20.dp, topEnd = 6.dp, bottomEnd = 6.dp),
                                color = pillTranslucent,
                                contentColor = contentWhite,
                                modifier = Modifier.size(width = 44.dp, height = 40.dp),
                            ) {
                                Box(contentAlignment = Alignment.Center) {
                                    Icon(Icons.Default.Share, contentDescription = "Share", modifier = Modifier.size(19.dp))
                                }
                            }
                            Surface(
                                onClick = { vm.toggleLike(song) },
                                shape = RoundedCornerShape(topStart = 6.dp, bottomStart = 6.dp, topEnd = 20.dp, bottomEnd = 20.dp),
                                color = pillTranslucent,
                                contentColor = if (isLiked) Color(0xFFFF6B81) else contentWhite,
                                modifier = Modifier.size(width = 44.dp, height = 40.dp),
                            ) {
                                Box(contentAlignment = Alignment.Center) {
                                    Icon(
                                        if (isLiked) Icons.Filled.Favorite else Icons.Outlined.FavoriteBorder,
                                        contentDescription = "Like",
                                        modifier = Modifier.size(20.dp),
                                    )
                                }
                            }
                        }
                    }
                }

                Spacer(Modifier.height(10.dp))

                // Expressive thin track slider with vertical bar thumb (matching Photos 1 & 2)
                Slider(
                    value = shownPos,
                    onValueChange = {
                        dragging = true
                        dragPos = it
                    },
                    onValueChangeFinished = {
                        vm.seekTo(dragPos.toLong())
                        dragging = false
                    },
                    valueRange = 0f..dur,
                    colors = SliderDefaults.colors(
                        thumbColor = contentWhite,
                        activeTrackColor = contentWhite,
                        inactiveTrackColor = contentWhite.copy(alpha = 0.28f),
                    ),
                    thumb = {
                        Box(
                            modifier = Modifier
                                .size(width = 4.dp, height = 22.dp)
                                .clip(RoundedCornerShape(2.dp))
                                .background(contentWhite),
                        )
                    },
                    track = { sliderState ->
                        val frac = ((sliderState.value - sliderState.valueRange.start) /
                            (sliderState.valueRange.endInclusive - sliderState.valueRange.start).coerceAtLeast(1f))
                            .coerceIn(0f, 1f)
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(4.dp)
                                .clip(CircleShape)
                                .background(contentWhite.copy(alpha = 0.28f)),
                        ) {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth(frac)
                                    .height(4.dp)
                                    .clip(CircleShape)
                                    .background(contentWhite),
                            )
                        }
                    },
                )
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                    Text(formatDurationMs(shownPos.toLong()), style = MaterialTheme.typography.bodySmall, color = contentMuted)
                    Text(formatDurationMs(state.durationMs), style = MaterialTheme.typography.bodySmall, color = contentMuted)
                }

                Spacer(Modifier.height(12.dp))

                // Transport Controls Row: Circular Prev | HUGE White Pill ("Play"/"Pause") | Circular Next
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Surface(
                        onClick = { vm.skipPrevious() },
                        shape = CircleShape,
                        color = pillTranslucent,
                        contentColor = contentWhite,
                        modifier = Modifier.size(62.dp),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(Icons.Default.SkipPrevious, contentDescription = "Previous", modifier = Modifier.size(28.dp))
                        }
                    }

                    Surface(
                        onClick = { vm.togglePlayPause() },
                        shape = RoundedCornerShape(34.dp),
                        color = contentWhite,
                        contentColor = Color(0xFF14110F),
                        modifier = Modifier
                            .weight(1f)
                            .height(68.dp),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            if (state.isBuffering) {
                                CircularProgressIndicator(
                                    modifier = Modifier.size(26.dp),
                                    strokeWidth = 2.5.dp,
                                    color = Color(0xFF14110F),
                                )
                            } else {
                                AnimatedContent(
                                    targetState = state.isPlaying,
                                    transitionSpec = { fadeIn(tween(150)).togetherWith(fadeOut(tween(110))) },
                                    label = "playPausePill",
                                ) { playing ->
                                    Row(
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.Center,
                                    ) {
                                        Icon(
                                            if (playing) Icons.Default.Pause else Icons.Default.PlayArrow,
                                            contentDescription = if (playing) "Pause" else "Play",
                                            modifier = Modifier.size(28.dp),
                                        )
                                        Spacer(Modifier.width(8.dp))
                                        Text(
                                            text = if (playing) "Pause" else "Play",
                                            fontSize = 19.sp,
                                            fontWeight = FontWeight.SemiBold,
                                        )
                                    }
                                }
                            }
                        }
                    }

                    Surface(
                        onClick = { vm.skipNext() },
                        enabled = state.queue.canNext,
                        shape = CircleShape,
                        color = pillTranslucent,
                        contentColor = contentWhite,
                        modifier = Modifier.size(62.dp),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(Icons.Default.SkipNext, contentDescription = "Next", modifier = Modifier.size(28.dp))
                        }
                    }
                }

                Spacer(Modifier.height(18.dp))

                // Bottom 5-button Connected Action Bar + detached More (⋮) circle (matching Photos 1 & 2)
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(bottom = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Row(
                        modifier = Modifier.weight(1f),
                        horizontalArrangement = Arrangement.spacedBy(3.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        ConnectedActionButton(
                            icon = Icons.AutoMirrored.Filled.QueueMusic,
                            contentDescription = "Queue",
                            active = state.playerTabIndex == 2,
                            shape = RoundedCornerShape(topStart = 20.dp, bottomStart = 20.dp, topEnd = 6.dp, bottomEnd = 6.dp),
                            modifier = Modifier.weight(1f),
                            onClick = { vm.setPlayerTab(if (state.playerTabIndex == 2) 0 else 2) },
                        )
                        ConnectedActionButton(
                            icon = Icons.Default.Bedtime,
                            contentDescription = "Sleep Timer",
                            active = state.sleepTimer.active,
                            shape = RoundedCornerShape(6.dp),
                            modifier = Modifier.weight(1f),
                            onClick = { showSleepDialog = true },
                        )
                        ConnectedActionButton(
                            icon = Icons.Default.Shuffle,
                            contentDescription = "Shuffle",
                            active = state.queue.isShuffled,
                            shape = RoundedCornerShape(6.dp),
                            modifier = Modifier.weight(1f),
                            onClick = { vm.toggleShuffle() },
                        )
                        ConnectedActionButton(
                            icon = Icons.Default.Lyrics,
                            contentDescription = "Lyrics",
                            active = state.playerTabIndex == 1,
                            shape = RoundedCornerShape(6.dp),
                            modifier = Modifier.weight(1f),
                            onClick = { vm.setPlayerTab(if (state.playerTabIndex == 1) 0 else 1) },
                        )
                        ConnectedActionButton(
                            icon = if (state.queue.repeatMode == 2) Icons.Default.RepeatOne else Icons.Default.Repeat,
                            contentDescription = "Repeat",
                            active = state.queue.repeatMode != 0,
                            shape = RoundedCornerShape(topStart = 6.dp, bottomStart = 6.dp, topEnd = 20.dp, bottomEnd = 20.dp),
                            modifier = Modifier.weight(1f),
                            onClick = { vm.cycleRepeat() },
                        )
                    }

                    Surface(
                        onClick = { showMoreSheet = true },
                        shape = CircleShape,
                        color = pillTranslucent,
                        contentColor = contentWhite,
                        modifier = Modifier.size(46.dp),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            if (isDownloading) {
                                CircularProgressIndicator(
                                    modifier = Modifier.size(18.dp),
                                    strokeWidth = 2.dp,
                                    color = contentWhite,
                                )
                            } else {
                                Icon(Icons.Default.MoreVert, contentDescription = "More options", modifier = Modifier.size(20.dp))
                            }
                        }
                    }
                }
            } else {
                // Fullscreen lyrics exit button
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 12.dp),
                    horizontalArrangement = Arrangement.Center,
                ) {
                    Surface(
                        onClick = { lyricsFullscreen = false },
                        shape = CircleShape,
                        color = pillTranslucent,
                        contentColor = contentWhite,
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 16.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(Icons.Default.FullscreenExit, contentDescription = null, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Exit fullscreen", style = MaterialTheme.typography.labelLarge)
                        }
                    }
                }
            }
        }
    }

    if (showMoreSheet) {
        ModalBottomSheet(
            onDismissRequest = { showMoreSheet = false },
            containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
        ) {
            Column(modifier = Modifier.padding(bottom = 24.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    ArtworkThumb(
                        url = song.thumbnail,
                        contentDescription = song.displayTitle(),
                        modifier = Modifier.size(50.dp).clip(RoundedCornerShape(10.dp)),
                    )
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(song.displayTitle(), fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(song.displayArtists(), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1)
                    }
                }
                HorizontalDivider(Modifier.padding(vertical = 6.dp))
                val itemColors = ListItemDefaults.colors(containerColor = Color.Transparent)
                ListItem(
                    headlineContent = {
                        Text(
                            when {
                                isDownloading -> "Downloading..."
                                isDownloaded -> "Downloaded (Offline ready)"
                                else -> "Download song"
                            },
                        )
                    },
                    leadingContent = {
                        when {
                            isDownloading -> CircularProgressIndicator(Modifier.size(22.dp), strokeWidth = 2.dp)
                            isDownloaded -> Icon(Icons.Default.CheckCircle, contentDescription = null, tint = MaterialTheme.colorScheme.primary)
                            else -> Icon(Icons.Default.Download, contentDescription = null)
                        }
                    },
                    colors = itemColors,
                    modifier = Modifier.clickable {
                        showMoreSheet = false
                        vm.downloadSong(song)
                    },
                )
                if (isDownloaded) {
                    ListItem(
                        headlineContent = { Text("Export to Music/Metrowave folder") },
                        leadingContent = { Icon(Icons.Default.FileUpload, contentDescription = null) },
                        colors = itemColors,
                        modifier = Modifier.clickable {
                            showMoreSheet = false
                            vm.exportDownloadedSong(song)
                        },
                    )
                }
                ListItem(
                    headlineContent = { Text("Add to playlist") },
                    leadingContent = { Icon(Icons.AutoMirrored.Filled.PlaylistAdd, contentDescription = null) },
                    colors = itemColors,
                    modifier = Modifier.clickable {
                        showMoreSheet = false
                        onAddToPlaylist(song)
                    },
                )
                ListItem(
                    headlineContent = { Text(if (state.libraryIds.contains(song.id)) "Remove from library" else "Save to library") },
                    leadingContent = { Icon(Icons.Default.LibraryAdd, contentDescription = null) },
                    colors = itemColors,
                    modifier = Modifier.clickable {
                        showMoreSheet = false
                        vm.toggleLibrary(song)
                    },
                )
                ListItem(
                    headlineContent = { Text("Equalizer & playback speed") },
                    leadingContent = { Icon(Icons.Default.Equalizer, contentDescription = null) },
                    colors = itemColors,
                    modifier = Modifier.clickable {
                        showMoreSheet = false
                        vm.setPlayerTab(3)
                    },
                )
                ListItem(
                    headlineContent = { Text("Share song") },
                    leadingContent = { Icon(Icons.Default.Share, contentDescription = null) },
                    colors = itemColors,
                    modifier = Modifier.clickable {
                        showMoreSheet = false
                        shareSong()
                    },
                )
            }
        }
    }

    if (showSleepDialog) {
        AlertDialog(
            onDismissRequest = { showSleepDialog = false },
            title = { Text("Sleep Timer") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (state.sleepTimer.active) {
                        val desc = if (state.sleepTimer.stopOnSongEnd) "Stops after current track"
                        else "Remaining: ${state.sleepTimer.remainingSeconds ?: 0}s"
                        Text(desc, color = MaterialTheme.colorScheme.primary)
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf(10L, 20L, 30L, 60L).forEach { mins ->
                            OutlinedButton(onClick = {
                                vm.updateSleepTimer("start", mins)
                                showSleepDialog = false
                            }) { Text("${mins}m") }
                        }
                    }
                    OutlinedButton(
                        onClick = {
                            vm.updateSleepTimer("endOfSong")
                            showSleepDialog = false
                        },
                        modifier = Modifier.fillMaxWidth(),
                    ) { Text("Stop after current song") }
                    if (state.sleepTimer.active) {
                        TextButton(onClick = {
                            vm.updateSleepTimer("cancel")
                            showSleepDialog = false
                        }) { Text("Cancel sleep timer", color = MaterialTheme.colorScheme.error) }
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = { showSleepDialog = false }) { Text("Close") }
            },
        )
    }
}

@Composable
private fun ConnectedActionButton(
    icon: ImageVector,
    contentDescription: String,
    active: Boolean,
    shape: RoundedCornerShape,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val bg by animateColorAsState(
        if (active) Color.White else Color.White.copy(alpha = 0.14f),
        animationSpec = tween(180),
        label = "connectedActionBg",
    )
    val fg by animateColorAsState(
        if (active) Color(0xFF1A1310) else Color.White,
        animationSpec = tween(180),
        label = "connectedActionFg",
    )
    Box(
        modifier = modifier
            .height(46.dp)
            .clip(shape)
            .background(bg)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick,
            ),
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = contentDescription, tint = fg, modifier = Modifier.size(20.dp))
    }
}

@Composable
private fun LyricsTab(
    state: MetrowaveUiState,
    vm: MetrowaveViewModel,
    modifier: Modifier = Modifier,
) {
    val lyr = state.lyrics
    val lines = lyr?.lines.orEmpty()
    val song = vm.currentSong()

    Box(modifier = modifier.fillMaxSize()) {
        if (state.lyricsLoading) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = Color.White)
            }
        } else if (lyr == null || lines.isEmpty()) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text("No lyrics found for this track.", color = Color.White.copy(alpha = 0.7f))
                    Spacer(Modifier.height(10.dp))
                    TextButton(onClick = { vm.fetchLyricsForCurrent(true) }) {
                        Text("Retry", color = Color.White)
                    }
                }
            }
        } else {
            MetrolistLyricsView(
                lyrics = lyr,
                songId = song?.id.orEmpty(),
                isPlaying = state.isPlaying,
                playbackSpeed = state.speed,
                fallbackPositionMs = state.positionMs,
                readPositionMs = { vm.readPlaybackPositionMs() },
                preferWordSynced = state.settings.preferWordSyncedLyrics,
                onSeekMs = { vm.seekTo(it) },
                modifier = Modifier.fillMaxSize(),
            )
        }
    }
}

@Composable
private fun QueueTab(state: MetrowaveUiState, vm: MetrowaveViewModel) {
    LazyColumn(
        Modifier.fillMaxSize(),
        contentPadding = PaddingValues(vertical = 8.dp),
    ) {
        itemsIndexed(state.queue.entries, key = { _, e -> e.key }) { idx, entry ->
            val current = idx == state.queue.currentIndex
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(12.dp))
                    .clickable { vm.jumpToQueueIndex(idx) }
                    .background(if (current) Color.White.copy(alpha = 0.14f) else Color.Transparent)
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ArtworkThumb(url = entry.song.thumbnail, contentDescription = entry.song.displayTitle(), modifier = Modifier.size(44.dp))
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text(
                        entry.song.displayTitle(),
                        fontWeight = if (current) FontWeight.SemiBold else FontWeight.Normal,
                        color = if (current) Color.White else Color.White.copy(alpha = 0.85f),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        entry.song.displayArtists(),
                        style = MaterialTheme.typography.bodySmall,
                        color = Color.White.copy(alpha = 0.6f),
                        maxLines = 1,
                    )
                }
                IconButton(onClick = { vm.removeFromQueue(idx) }) {
                    Icon(Icons.Default.Close, contentDescription = "Remove", tint = Color.White.copy(alpha = 0.7f))
                }
            }
        }
    }
}

@Composable
private fun EqualizerTab(state: MetrowaveUiState, vm: MetrowaveViewModel) {
    var autoEqQuery by remember { mutableStateOf("") }
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item(key = "eq_toggle") {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Text("Hardware Parametric EQ", style = MaterialTheme.typography.titleMedium, color = Color.White, modifier = Modifier.weight(1f))
                Switch(
                    checked = state.settings.equalizerEnabled,
                    onCheckedChange = { vm.updateSetting("equalizerEnabled", "bool", it.toString()) },
                )
            }
        }
        item(key = "eq_presets") {
            Text("Presets", style = MaterialTheme.typography.labelLarge, color = Color.White.copy(alpha = 0.7f))
            LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                items(state.eqCatalog.presets, key = { it.id }) { prof ->
                    FilterChip(
                        selected = state.settings.equalizerProfileJson.contains("\"id\":\"${prof.id}\""),
                        onClick = { vm.selectEqPreset(prof) },
                        label = { Text(prof.name) },
                    )
                }
            }
        }
        item(key = "eq_tempo") {
            Text("Playback Speed: ${"%.2fx".format(state.speed)}", style = MaterialTheme.typography.bodyMedium, color = Color.White)
            Slider(value = state.speed, onValueChange = { vm.setTempo(it, state.pitch) }, valueRange = 0.5f..2.0f)
            Text("Pitch: ${"%.2fx".format(state.pitch)}", style = MaterialTheme.typography.bodyMedium, color = Color.White)
            Slider(value = state.pitch, onValueChange = { vm.setTempo(state.speed, it) }, valueRange = 0.5f..1.5f)
            TextButton(onClick = { vm.setTempo(1.0f, 1.0f) }) { Text("Reset speed & pitch", color = Color.White) }
        }
        item(key = "autoeq_hdr") {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Text("AutoEq Headphone Database", style = MaterialTheme.typography.titleMedium, color = Color.White, modifier = Modifier.weight(1f))
                Button(onClick = { vm.loadAutoEqIndex() }) { Text("Load Index") }
            }
            if (state.autoEqIndex.isNotEmpty()) {
                OutlinedTextField(
                    value = autoEqQuery,
                    onValueChange = { autoEqQuery = it },
                    label = { Text("Filter headphones (e.g. Sony WH-1000XM5)") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
        val filteredAutoEq = if (autoEqQuery.isBlank()) state.autoEqIndex.take(25)
        else state.autoEqIndex.filter { it.name.contains(autoEqQuery, ignoreCase = true) }.take(40)
        items(filteredAutoEq, key = { it.path }) { entry ->
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { vm.applyAutoEqEntry(entry) }
                    .padding(vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f)) {
                    Text(entry.name, style = MaterialTheme.typography.bodyLarge, color = Color.White)
                    Text("${entry.source} • ${entry.rig}", style = MaterialTheme.typography.bodySmall, color = Color.White.copy(alpha = 0.65f))
                }
            }
        }
    }
}
