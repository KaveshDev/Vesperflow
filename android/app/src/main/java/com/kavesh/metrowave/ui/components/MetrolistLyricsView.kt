package com.kavesh.metrowave.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.interaction.DragInteraction
import androidx.compose.foundation.interaction.MutableInteractionSource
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
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Sync
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.structuralEqualityPolicy
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kavesh.metrowave.model.LyricsLine
import com.kavesh.metrowave.model.LyricsPayloadDto
import com.kavesh.metrowave.model.LyricsWord
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.sin

private const val INSTRUMENTAL_GAP_THRESHOLD_MS = 7000L
private const val LINE_LOOK_AHEAD_MS = 100L

@Composable
fun MetrolistLyricsView(
    lyrics: LyricsPayloadDto,
    songId: String,
    isPlaying: Boolean,
    playbackSpeed: Float,
    fallbackPositionMs: Long,
    readPositionMs: () -> Long,
    preferWordSynced: Boolean,
    onSeekMs: (Long) -> Unit,
    modifier: Modifier = Modifier,
) {
    val lines = lyrics.lines
    val isPlain = lyrics.timingKind == "Plain" ||
        lines.all { it.time <= 0L && it.endTime == null && it.words.isNullOrEmpty() }
    val hasSyncedTiming = !isPlain && lines.isNotEmpty()
    val hasMultiSinger = remember(lines) {
        lines.mapNotNull { it.agent?.trim()?.takeIf(String::isNotEmpty) }.distinct().size > 1
    }

    val latestReadPosition by rememberUpdatedState(readPositionMs)
    val framePositionState = remember(songId) { mutableLongStateOf(fallbackPositionMs) }
    LaunchedEffect(songId, isPlaying, playbackSpeed, hasSyncedTiming) {
        if (!hasSyncedTiming) return@LaunchedEffect
        var anchorPos = latestReadPosition()
        var anchorNanos = -1L
        framePositionState.longValue = anchorPos
        while (isActive) {
            withFrameNanos { frameNanos ->
                val live = latestReadPosition()
                if (!isPlaying || anchorNanos < 0L) {
                    anchorPos = live
                    anchorNanos = frameNanos
                    framePositionState.longValue = live
                } else {
                    val speed = playbackSpeed.coerceIn(0.25f, 3.0f)
                    val elapsedMs = ((frameNanos - anchorNanos) / 1_000_000.0 * speed).toLong()
                    val projected = anchorPos + elapsedMs
                    if (abs(live - projected) > 90L) {
                        anchorPos = live
                        anchorNanos = frameNanos
                        framePositionState.longValue = live
                    } else {
                        framePositionState.longValue = projected.coerceAtLeast(0L)
                    }
                }
            }
        }
    }

    val effectivePositionProvider: () -> Long = remember(framePositionState, lyrics.offsetMs) {
        { (framePositionState.longValue + lyrics.offsetMs).coerceAtLeast(0L) }
    }

    val primaryActiveIdx by remember(lines, hasSyncedTiming, effectivePositionProvider) {
        derivedStateOf(structuralEqualityPolicy()) {
            if (!hasSyncedTiming) {
                -1
            } else {
                val pos = effectivePositionProvider() + LINE_LOOK_AHEAD_MS
                lines.indexOfLast { it.time <= pos }
            }
        }
    }

    val showIntroIndicator by remember(lines, hasSyncedTiming, effectivePositionProvider) {
        derivedStateOf(structuralEqualityPolicy()) {
            if (!hasSyncedTiming || lines.isEmpty()) {
                false
            } else {
                val firstTime = lines.first().time
                firstTime >= INSTRUMENTAL_GAP_THRESHOLD_MS &&
                    effectivePositionProvider() < firstTime - 150L
            }
        }
    }

    val listState = rememberLazyListState()
    val scope = rememberCoroutineScope()
    val density = LocalDensity.current

    var viewportHeightPx by remember { mutableIntStateOf(0) }
    var isAutoScrollEnabled by remember(songId) { mutableStateOf(true) }
    var programmaticScrolls by remember(songId) { mutableIntStateOf(0) }

    // Detect manual touch drag / wheel scroll to pause auto-scroll.
    val nestedScroll = remember(songId) {
        object : NestedScrollConnection {
            override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
                if (source == NestedScrollSource.UserInput &&
                    programmaticScrolls == 0 &&
                    abs(available.y) > 1.5f
                ) {
                    isAutoScrollEnabled = false
                }
                return Offset.Zero
            }
        }
    }

    LaunchedEffect(listState, songId) {
        listState.interactionSource.interactions.collect { interaction ->
            if (interaction is DragInteraction.Start) {
                isAutoScrollEnabled = false
            }
        }
    }

    val scrollAnchorLazyIdx by remember(showIntroIndicator, primaryActiveIdx) {
        derivedStateOf(structuralEqualityPolicy()) {
            when {
                showIntroIndicator -> 0
                primaryActiveIdx >= 0 -> primaryActiveIdx
                else -> -1
            }
        }
    }

    // Center active lyric line vertically using exact measured item bounds.
    LaunchedEffect(songId, hasSyncedTiming, viewportHeightPx) {
        if (!hasSyncedTiming || viewportHeightPx <= 0) return@LaunchedEffect
        snapshotFlow {
            if (!isAutoScrollEnabled || scrollAnchorLazyIdx < 0) null else scrollAnchorLazyIdx
        }.collectLatest { targetIdx ->
            if (targetIdx == null) return@collectLatest
            programmaticScrolls++
            try {
                var item = listState.layoutInfo.visibleItemsInfo.firstOrNull { it.index == targetIdx }
                if (item == null) {
                    runCatching { listState.animateScrollToItem(targetIdx, 0) }
                    withFrameNanos { }
                    item = listState.layoutInfo.visibleItemsInfo.firstOrNull { it.index == targetIdx }
                }
                if (item != null) {
                    val info = listState.layoutInfo
                    val viewportCenter = info.viewportStartOffset + info.viewportSize.height / 2
                    val itemCenter = item.offset + item.size / 2
                    val delta = (itemCenter - viewportCenter).toFloat()
                    if (abs(delta) > 2f) {
                        runCatching {
                            listState.animateScrollBy(
                                value = delta,
                                animationSpec = tween(durationMillis = 360, easing = FastOutSlowInEasing),
                            )
                        }
                    }
                }
            } finally {
                programmaticScrolls = (programmaticScrolls - 1).coerceAtLeast(0)
            }
        }
    }

    val activeClearBand by remember(listState, scrollAnchorLazyIdx, viewportHeightPx) {
        derivedStateOf(structuralEqualityPolicy()) {
            if (viewportHeightPx <= 0 || scrollAnchorLazyIdx < 0) return@derivedStateOf null
            val info = listState.layoutInfo
            val activeItem = info.visibleItemsInfo.firstOrNull { it.index == scrollAnchorLazyIdx }
                ?: return@derivedStateOf null
            val topInViewport = (activeItem.offset - info.viewportStartOffset).toFloat()
            val bottomInViewport = topInViewport + activeItem.size.toFloat()
            val padPx = with(density) { 14.dp.toPx() }
            val h = viewportHeightPx.toFloat()
            val topFrac = ((topInViewport - padPx) / h).coerceIn(0f, 0.5f)
            val bottomFrac = ((bottomInViewport + padPx) / h).coerceIn(0.5f, 1f)
            topFrac to bottomFrac
        }
    }

    val blurTopEndFraction by animateFloatAsState(
        targetValue = activeClearBand?.first ?: 0.16f,
        animationSpec = tween(durationMillis = 300, easing = FastOutSlowInEasing),
        label = "lyricsBlurTopEnd",
    )
    val blurBottomStartFraction by animateFloatAsState(
        targetValue = activeClearBand?.second ?: 0.84f,
        animationSpec = tween(durationMillis = 300, easing = FastOutSlowInEasing),
        label = "lyricsBlurBottomStart",
    )

    val halfViewportDp = with(density) {
        (viewportHeightPx * 0.5f).toDp().coerceAtLeast(140.dp)
    }

    Box(
        modifier = modifier
            .fillMaxSize()
            .onSizeChanged { viewportHeightPx = it.height },
    ) {
        val fadeEdgeDp = with(density) { (viewportHeightPx * 0.16f).toDp().coerceIn(56.dp, 120.dp) }

        Box(
            modifier = Modifier
                .fillMaxSize()
                .fadingEdge(top = fadeEdgeDp, bottom = fadeEdgeDp + 16.dp)
                .lyricsProgressiveBlur(
                    topStartFraction = 0f,
                    topEndFraction = blurTopEndFraction,
                    bottomStartFraction = blurBottomStartFraction,
                    bottomEndFraction = 1f,
                    maxRadius = 8.dp,
                    enabled = hasSyncedTiming && isAutoScrollEnabled && activeClearBand != null,
                ),
        ) {
            LazyColumn(
                state = listState,
                contentPadding = PaddingValues(
                    top = halfViewportDp,
                    bottom = halfViewportDp + 48.dp,
                    start = 24.dp,
                    end = 24.dp,
                ),
                verticalArrangement = Arrangement.spacedBy(20.dp),
                modifier = Modifier
                    .fillMaxSize()
                    .nestedScroll(nestedScroll),
            ) {
                if (showIntroIndicator) {
                    item(key = "intro_gap") {
                        val firstTime = lines.first().time.coerceAtLeast(1L)
                        InstrumentalIntervalIndicator(
                            progressProvider = {
                                (effectivePositionProvider().toFloat() / firstTime.toFloat()).coerceIn(0f, 1f)
                            },
                            centered = true,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }

                itemsIndexed(
                    items = lines,
                    key = { idx, line -> "${idx}_${line.time}" },
                ) { idx, line ->
                    val nextLine = lines.getOrNull(idx + 1)
                    val explicitEndMs = line.endTime?.takeIf { it > line.time }
                    val hasInterludeGap = nextLine != null &&
                        explicitEndMs != null &&
                        (nextLine.time - explicitEndMs) >= INSTRUMENTAL_GAP_THRESHOLD_MS

                    val inInterlude by remember(idx, hasInterludeGap, explicitEndMs, nextLine, effectivePositionProvider) {
                        derivedStateOf(structuralEqualityPolicy()) {
                            if (!hasInterludeGap || explicitEndMs == null || nextLine == null) {
                                false
                            } else {
                                val pos = effectivePositionProvider()
                                pos >= explicitEndMs && pos < nextLine.time
                            }
                        }
                    }

                    val isLineActive by remember(idx, primaryActiveIdx, hasSyncedTiming, hasInterludeGap, explicitEndMs, nextLine, effectivePositionProvider) {
                        derivedStateOf(structuralEqualityPolicy()) {
                            if (!hasSyncedTiming) {
                                false
                            } else if (hasInterludeGap && explicitEndMs != null && nextLine != null) {
                                val pos = effectivePositionProvider()
                                pos >= line.time && pos < explicitEndMs
                            } else {
                                val lineEndMs = explicitEndMs ?: nextLine?.time ?: Long.MAX_VALUE
                                idx == primaryActiveIdx ||
                                    (effectivePositionProvider() >= line.time && effectivePositionProvider() < lineEndMs)
                            }
                        }
                    }

                    val distance = if (primaryActiveIdx >= 0) abs(idx - primaryActiveIdx) else 0
                    val targetScale = when {
                        !hasSyncedTiming -> 1.0f
                        isLineActive -> 1.0f
                        !isAutoScrollEnabled -> 0.96f
                        distance == 1 -> 0.94f
                        distance in 2..3 -> 0.89f
                        else -> 0.85f
                    }
                    val animScale by animateFloatAsState(
                        targetValue = targetScale,
                        animationSpec = spring(
                            dampingRatio = Spring.DampingRatioNoBouncy,
                            stiffness = Spring.StiffnessMediumLow,
                        ),
                        label = "lyric_scale",
                    )

                    val targetAlpha = when {
                        !hasSyncedTiming -> 0.92f
                        isLineActive -> 1.0f
                        !isAutoScrollEnabled -> 0.72f
                        distance == 1 -> 0.44f
                        else -> 0.28f
                    }
                    val animAlpha by animateFloatAsState(
                        targetValue = targetAlpha,
                        animationSpec = tween(durationMillis = 280, easing = FastOutSlowInEasing),
                        label = "lyric_alpha",
                    )

                    val alignment = remember(line.agent, hasMultiSinger) {
                        if (!hasMultiSinger) {
                            Alignment.CenterHorizontally
                        } else {
                            when (line.agent?.trim()?.lowercase()) {
                                "v2", "v3", "v2000", "right" -> Alignment.End
                                "v1000", "both", "chorus" -> Alignment.CenterHorizontally
                                else -> Alignment.Start
                            }
                        }
                    }
                    val textAlign = when (alignment) {
                        Alignment.End -> TextAlign.End
                        Alignment.Start -> TextAlign.Start
                        else -> TextAlign.Center
                    }
                    val scalePivot = when (alignment) {
                        Alignment.End -> TransformOrigin(1f, 0.5f)
                        Alignment.Start -> TransformOrigin(0f, 0.5f)
                        else -> TransformOrigin(0.5f, 0.5f)
                    }

                    val activeColor = MaterialTheme.colorScheme.onSurface
                    val inactiveColor = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.85f)
                    val accentColor = MaterialTheme.colorScheme.primary

                    val hasWordTimings = preferWordSynced &&
                        !line.words.isNullOrEmpty() &&
                        line.words.any { !it.isLineTimed && it.endTimeMs > it.startTimeMs }

                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalAlignment = alignment,
                    ) {
                        Column(
                            horizontalAlignment = alignment,
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(12.dp))
                                .clickable(
                                    interactionSource = remember { MutableInteractionSource() },
                                    indication = null,
                                ) {
                                    if (hasSyncedTiming) {
                                        isAutoScrollEnabled = true
                                        onSeekMs(line.time)
                                    }
                                }
                                .graphicsLayer {
                                    scaleX = animScale
                                    scaleY = animScale
                                    transformOrigin = scalePivot
                                    alpha = animAlpha
                                }
                                .padding(vertical = 4.dp),
                        ) {
                            if (hasWordTimings && isLineActive) {
                                AppleWordSyncedLine(
                                    words = line.words.orEmpty(),
                                    positionProvider = effectivePositionProvider,
                                    activeColor = activeColor,
                                    glowColor = accentColor,
                                    alignment = alignment,
                                )
                            } else {
                                Text(
                                    text = line.text,
                                    textAlign = textAlign,
                                    style = TextStyle(
                                        fontSize = if (line.isBackground) 20.sp else 27.sp,
                                        lineHeight = if (line.isBackground) 26.sp else 35.sp,
                                        fontWeight = FontWeight.Bold,
                                        letterSpacing = (-0.4).sp,
                                        color = if (isLineActive) activeColor else inactiveColor,
                                        shadow = if (isLineActive) {
                                            Shadow(
                                                color = accentColor.copy(alpha = 0.28f),
                                                offset = Offset.Zero,
                                                blurRadius = 18f,
                                            )
                                        } else {
                                            null
                                        },
                                    ),
                                )
                            }

                            if (!line.backgroundText.isNullOrBlank()) {
                                Spacer(Modifier.height(4.dp))
                                Text(
                                    text = line.backgroundText,
                                    textAlign = textAlign,
                                    style = TextStyle(
                                        fontSize = 18.sp,
                                        lineHeight = 24.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        color = activeColor.copy(alpha = if (isLineActive) 0.78f else 0.55f),
                                    ),
                                )
                            }

                            if (!line.romanizedText.isNullOrBlank()) {
                                Spacer(Modifier.height(4.dp))
                                Text(
                                    text = line.romanizedText,
                                    textAlign = textAlign,
                                    style = MaterialTheme.typography.bodyMedium.copy(
                                        fontWeight = FontWeight.Medium,
                                        color = accentColor.copy(alpha = if (isLineActive) 0.9f else 0.65f),
                                    ),
                                )
                            }

                            if (!line.translatedText.isNullOrBlank()) {
                                Spacer(Modifier.height(4.dp))
                                Text(
                                    text = line.translatedText,
                                    textAlign = textAlign,
                                    style = MaterialTheme.typography.bodyLarge.copy(
                                        fontWeight = FontWeight.Medium,
                                        color = MaterialTheme.colorScheme.secondary.copy(
                                            alpha = if (isLineActive) 0.95f else 0.7f,
                                        ),
                                    ),
                                )
                            }
                        }

                        if (inInterlude && explicitEndMs != null && nextLine != null) {
                            val gapDuration = (nextLine.time - explicitEndMs).coerceAtLeast(1L)
                            Spacer(Modifier.height(14.dp))
                            InstrumentalIntervalIndicator(
                                progressProvider = {
                                    ((effectivePositionProvider() - explicitEndMs).toFloat() / gapDuration.toFloat())
                                        .coerceIn(0f, 1f)
                                },
                                centered = alignment == Alignment.CenterHorizontally,
                            )
                        }
                    }
                }
            }
        }

        // Manual-scroll resume Sync pill
        AnimatedVisibility(
            visible = hasSyncedTiming && !isAutoScrollEnabled,
            enter = fadeIn(tween(180)) + slideInVertically { it / 2 },
            exit = fadeOut(tween(180)) + slideOutVertically { it / 2 },
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(bottom = 18.dp),
        ) {
            FilledTonalButton(
                onClick = {
                    isAutoScrollEnabled = true
                    if (scrollAnchorLazyIdx >= 0 && viewportHeightPx > 0) {
                        scope.launch {
                            programmaticScrolls++
                            try {
                                var item = listState.layoutInfo.visibleItemsInfo.firstOrNull { it.index == scrollAnchorLazyIdx }
                                if (item == null) {
                                    runCatching { listState.animateScrollToItem(scrollAnchorLazyIdx, 0) }
                                    withFrameNanos { }
                                    item = listState.layoutInfo.visibleItemsInfo.firstOrNull { it.index == scrollAnchorLazyIdx }
                                }
                                if (item != null) {
                                    val info = listState.layoutInfo
                                    val viewportCenter = info.viewportStartOffset + info.viewportSize.height / 2
                                    val itemCenter = item.offset + item.size / 2
                                    val delta = (itemCenter - viewportCenter).toFloat()
                                    if (abs(delta) > 2f) {
                                        runCatching {
                                            listState.animateScrollBy(
                                                value = delta,
                                                animationSpec = tween(durationMillis = 320, easing = FastOutSlowInEasing),
                                            )
                                        }
                                    }
                                }
                            } finally {
                                programmaticScrolls = (programmaticScrolls - 1).coerceAtLeast(0)
                            }
                        }
                    }
                },
                shape = CircleShape,
                contentPadding = PaddingValues(horizontal = 18.dp, vertical = 10.dp),
                colors = ButtonDefaults.filledTonalButtonColors(
                    containerColor = MaterialTheme.colorScheme.surfaceContainerHighest.copy(alpha = 0.94f),
                ),
            ) {
                Icon(
                    imageVector = Icons.Default.Sync,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(Modifier.width(6.dp))
                Text("Sync", fontWeight = FontWeight.SemiBold)
            }
        }
    }
}

private data class IndexedWordToken(
    val globalIdx: Int,
    val word: LyricsWord,
)

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun AppleWordSyncedLine(
    words: List<LyricsWord>,
    positionProvider: () -> Long,
    activeColor: Color,
    glowColor: Color,
    alignment: Alignment.Horizontal,
) {
    val flowHorizontal = when (alignment) {
        Alignment.Start -> Arrangement.Start
        Alignment.End -> Arrangement.End
        else -> Arrangement.Center
    }
    val unlitColor = activeColor.copy(alpha = 0.34f)
    val density = LocalDensity.current

    // Group syllables without trailing spaces so multi-syllable words never wrap mid-word across lines.
    val wordGroups = remember(words) {
        val groups = mutableListOf<List<IndexedWordToken>>()
        var current = mutableListOf<IndexedWordToken>()
        words.forEachIndexed { idx, w ->
            current.add(IndexedWordToken(idx, w))
            if (w.hasTrailingSpace || idx == words.lastIndex) {
                groups.add(current)
                current = mutableListOf()
            }
        }
        if (current.isNotEmpty()) groups.add(current)
        groups
    }

    val positionMs = positionProvider()

    FlowRow(
        horizontalArrangement = flowHorizontal,
        verticalArrangement = Arrangement.spacedBy(2.dp),
        modifier = Modifier.fillMaxWidth(),
    ) {
        wordGroups.forEach { group ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                group.forEach { (idx, w) ->
                    val startMs = w.startTimeMs
                    val endMs = w.endTimeMs.coerceAtLeast(startMs + 80L)
                    val durationMs = (endMs - startMs).coerceAtLeast(1L)
                    val p = ((positionMs - startMs).toFloat() / durationMs.toFloat()).coerceIn(0f, 1f)
                    val isWordActive = positionMs in startMs..endMs
                    val isSustained = durationMs >= 950L
                    val envelope = if (p > 0f && p < 1f) sin(p * PI).toFloat() else 0f

                    val liftPx = with(density) {
                        val maxLift = if (isSustained) 3.2.dp else 2.2.dp
                        -(maxLift * envelope).toPx()
                    }
                    val wordScale = if (isSustained) {
                        1f + 0.065f * envelope
                    } else {
                        1f + 0.03f * envelope
                    }

                    val wordStyle = when {
                        p <= 0f -> TextStyle(
                            fontSize = if (w.isBackground) 20.sp else 27.sp,
                            lineHeight = if (w.isBackground) 26.sp else 35.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = (-0.4).sp,
                            color = unlitColor,
                        )
                        p >= 1f -> TextStyle(
                            fontSize = if (w.isBackground) 20.sp else 27.sp,
                            lineHeight = if (w.isBackground) 26.sp else 35.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = (-0.4).sp,
                            color = activeColor,
                            shadow = if (isSustained) {
                                Shadow(
                                    color = glowColor.copy(alpha = 0.28f),
                                    offset = Offset.Zero,
                                    blurRadius = 14f,
                                )
                            } else {
                                null
                            },
                        )
                        else -> {
                            val leftStop = (p - 0.12f).coerceIn(0f, 1f)
                            val rightStop = (p + 0.12f).coerceIn(leftStop + 0.001f, 1.001f).coerceAtMost(1f)
                            val stops = buildList {
                                add(0f to activeColor)
                                if (leftStop > 0f) add(leftStop to activeColor)
                                if (rightStop < 1f) {
                                    add(rightStop to unlitColor)
                                    add(1f to unlitColor)
                                } else {
                                    add(1f to activeColor.copy(alpha = 0.6f))
                                }
                            }
                            TextStyle(
                                fontSize = if (w.isBackground) 20.sp else 27.sp,
                                lineHeight = if (w.isBackground) 26.sp else 35.sp,
                                fontWeight = FontWeight.Bold,
                                letterSpacing = (-0.4).sp,
                                brush = Brush.horizontalGradient(colorStops = stops.toTypedArray()),
                                shadow = if (isWordActive && isSustained) {
                                    Shadow(
                                        color = glowColor.copy(alpha = 0.45f * envelope),
                                        offset = Offset.Zero,
                                        blurRadius = 22f,
                                    )
                                } else if (isWordActive) {
                                    Shadow(
                                        color = glowColor.copy(alpha = 0.22f * envelope),
                                        offset = Offset.Zero,
                                        blurRadius = 12f,
                                    )
                                } else {
                                    null
                                },
                            )
                        }
                    }

                    val displayText = if (w.hasTrailingSpace && idx < words.lastIndex) {
                        "${w.text} "
                    } else {
                        w.text
                    }

                    Text(
                        text = displayText,
                        style = wordStyle,
                        modifier = Modifier.graphicsLayer {
                            translationY = liftPx
                            scaleX = wordScale
                            scaleY = wordScale
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun InstrumentalIntervalIndicator(
    progressProvider: () -> Float,
    centered: Boolean,
    modifier: Modifier = Modifier,
) {
    val progress = progressProvider()
    Row(
        modifier = modifier.padding(vertical = 8.dp),
        horizontalArrangement = if (centered) Arrangement.Center else Arrangement.Start,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        val dots = 3
        for (i in 0 until dots) {
            val dotThreshold = i.toFloat() / dots.toFloat()
            val dotSpan = 1f / dots.toFloat()
            val active = ((progress - dotThreshold) / dotSpan).coerceIn(0f, 1f)
            val scale = 0.78f + 0.36f * sin(active * PI).toFloat()
            val alpha = 0.30f + 0.70f * active
            Box(
                modifier = Modifier
                    .padding(horizontal = 4.dp)
                    .size(10.dp)
                    .graphicsLayer {
                        scaleX = scale
                        scaleY = scale
                        this.alpha = alpha
                    }
                    .clip(CircleShape)
                    .background(MaterialTheme.colorScheme.onSurface),
            )
        }
    }
}
