package com.kavesh.metrowave.ui.screens

import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.Mic
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kavesh.metrowave.viewmodel.MetrowaveUiState
import com.kavesh.metrowave.viewmodel.MetrowaveViewModel
import com.kavesh.metrowave.viewmodel.NavDest
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

/**
 * 1:1 Metrolist Song Recognition screen (organic pulsing blob mic button + back & history top bar).
 */
@Composable
fun RecognitionScreen(
    state: MetrowaveUiState,
    vm: MetrowaveViewModel,
    onTriggerRecognize: () -> Unit,
) {
    val primary = MaterialTheme.colorScheme.primary
    val bgColor = lerp(Color(0xFF14100E), primary, 0.06f)
    val outerBlobColor = lerp(Color(0xFF4A3127), primary, 0.35f)
    val innerBlobColor = lerp(Color(0xFFE8B5A0), primary, 0.45f)
    val iconTint = Color(0xFF3E2218)

    val listening = state.recognizing
    val inf = rememberInfiniteTransition(label = "recognitionBlob")
    val phase by inf.animateFloat(
        initialValue = 0f,
        targetValue = (2f * PI).toFloat(),
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = if (listening) 2200 else 6000, easing = LinearEasing),
            repeatMode = RepeatMode.Restart,
        ),
        label = "blobPhase",
    )
    val pulse by inf.animateFloat(
        initialValue = if (listening) 0.96f else 0.99f,
        targetValue = if (listening) 1.09f else 1.02f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = if (listening) 700 else 2600, easing = FastOutSlowInEasing),
            repeatMode = RepeatMode.Reverse,
        ),
        label = "blobPulse",
    )

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(bgColor),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 8.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            IconButton(onClick = { vm.navigateBack() }) {
                Icon(
                    Icons.AutoMirrored.Filled.ArrowBack,
                    contentDescription = "Back",
                    tint = Color.White,
                )
            }
            IconButton(onClick = { vm.navigate(NavDest.History) }) {
                Icon(
                    Icons.Default.History,
                    contentDescription = "Recognition history",
                    tint = Color.White,
                )
            }
        }

        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth(),
            verticalArrangement = Arrangement.Center,
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Box(
                modifier = Modifier
                    .size(210.dp)
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = onTriggerRecognize,
                    ),
                contentAlignment = Alignment.Center,
            ) {
                Canvas(modifier = Modifier.fillMaxSize()) {
                    val cx = size.width / 2f
                    val cy = size.height / 2f
                    val outerR = (size.minDimension * 0.44f) * pulse
                    val innerR = (size.minDimension * 0.30f) * pulse
                    drawPath(
                        path = organicBlobPath(cx, cy, outerR, phase, amp = if (listening) 0.11f else 0.06f, lobes = 5),
                        color = outerBlobColor,
                    )
                    drawPath(
                        path = organicBlobPath(cx, cy, innerR, -phase * 1.15f, amp = if (listening) 0.10f else 0.05f, lobes = 4),
                        color = innerBlobColor,
                    )
                }
                Icon(
                    imageVector = Icons.Default.Mic,
                    contentDescription = "Tap to recognize",
                    tint = iconTint,
                    modifier = Modifier.size(44.dp),
                )
            }

            Spacer(Modifier.height(28.dp))

            Text(
                text = if (listening) "Listening..." else "Tap to recognize",
                fontSize = 19.sp,
                fontWeight = FontWeight.SemiBold,
                color = Color.White,
            )
            if (listening) {
                Spacer(Modifier.height(6.dp))
                Text(
                    text = "Hold near the music source",
                    style = MaterialTheme.typography.bodySmall,
                    color = Color.White.copy(alpha = 0.65f),
                )
            }
        }
    }
}

private fun organicBlobPath(
    cx: Float,
    cy: Float,
    baseRadius: Float,
    phase: Float,
    amp: Float,
    lobes: Int,
): Path {
    val steps = 72
    val path = Path()
    for (i in 0..steps) {
        val theta = (i.toFloat() / steps) * (2f * PI).toFloat()
        val wave = sin(theta * lobes + phase) * 0.6f + cos(theta * (lobes - 2).coerceAtLeast(2) - phase * 0.7f) * 0.4f
        val r = baseRadius * (1f + amp * wave)
        val x = cx + r * cos(theta)
        val y = cy + r * sin(theta)
        if (i == 0) path.moveTo(x, y) else path.lineTo(x, y)
    }
    path.close()
    return path
}
