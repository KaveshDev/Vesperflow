package com.kavesh.metrowave.ui.components

import android.graphics.RenderEffect
import android.graphics.RuntimeShader
import android.os.Build
import androidx.annotation.RequiresApi
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.asComposeRenderEffect
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

fun Modifier.fadingEdge(
    top: Dp = 0.dp,
    bottom: Dp = 0.dp,
    left: Dp = 0.dp,
    right: Dp = 0.dp,
): Modifier = graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen).drawWithContent {
    drawContent()
    val h = size.height
    val w = size.width
    if (h <= 0f || w <= 0f) return@drawWithContent
    val topPx = top.toPx().coerceIn(0f, h * 0.45f)
    val bottomPx = bottom.toPx().coerceIn(0f, h * 0.45f)
    val leftPx = left.toPx().coerceIn(0f, w * 0.45f)
    val rightPx = right.toPx().coerceIn(0f, w * 0.45f)

    if (topPx > 0f) {
        drawRect(
            brush = Brush.verticalGradient(
                colors = listOf(Color.Transparent, Color.Black),
                startY = 0f,
                endY = topPx,
            ),
            blendMode = BlendMode.DstIn,
        )
    }
    if (bottomPx > 0f) {
        drawRect(
            brush = Brush.verticalGradient(
                colors = listOf(Color.Black, Color.Transparent),
                startY = h - bottomPx,
                endY = h,
            ),
            blendMode = BlendMode.DstIn,
        )
    }
    if (leftPx > 0f) {
        drawRect(
            brush = Brush.horizontalGradient(
                colors = listOf(Color.Transparent, Color.Black),
                startX = 0f,
                endX = leftPx,
            ),
            blendMode = BlendMode.DstIn,
        )
    }
    if (rightPx > 0f) {
        drawRect(
            brush = Brush.horizontalGradient(
                colors = listOf(Color.Black, Color.Transparent),
                startX = w - rightPx,
                endX = w,
            ),
            blendMode = BlendMode.DstIn,
        )
    }
}

private const val PROGRESSIVE_BLUR_VERTICAL_H_SKSL = """
uniform shader content;
uniform float blurRadius;
uniform float4 crop;
uniform float topStartY;
uniform float topEndY;
uniform float bottomStartY;
uniform float bottomEndY;

float getIntensity(float y) {
    float top = 0.0;
    if (topEndY > topStartY) {
        float f = clamp((topEndY - y) / max(topEndY - topStartY, 1.0), 0.0, 1.0);
        top = f * f * (3.0 - 2.0 * f);
    }
    float bottom = 0.0;
    if (bottomEndY > bottomStartY) {
        float f = clamp((y - bottomStartY) / max(bottomEndY - bottomStartY, 1.0), 0.0, 1.0);
        bottom = f * f * (3.0 - 2.0 * f);
    }
    return max(top, bottom);
}

float4 blurH(float2 coord, float radius) {
    if (radius <= 0.001) {
        return content.eval(coord);
    }

    float4 result = content.eval(coord);
    float stepDist = radius / 10.0;

    for (float k = 1.0; k <= 10.0; k += 1.0) {
        float weight = exp(-k * k * 0.03462604);
        float2 offset = float2(k * stepDist, 0.0);
        float2 coord1 = clamp(coord - offset, crop.xy, crop.zw);
        float2 coord2 = clamp(coord + offset, crop.xy, crop.zw);
        result += (content.eval(coord1) + content.eval(coord2)) * weight;
    }

    return result / 9.47198;
}

half4 main(float2 coord) {
    float radius = blurRadius * getIntensity(coord.y);
    return half4(blurH(coord, radius));
}
"""

private const val PROGRESSIVE_BLUR_VERTICAL_V_SKSL = """
uniform shader content;
uniform float blurRadius;
uniform float4 crop;
uniform float topStartY;
uniform float topEndY;
uniform float bottomStartY;
uniform float bottomEndY;

float getIntensity(float y) {
    float top = 0.0;
    if (topEndY > topStartY) {
        float f = clamp((topEndY - y) / max(topEndY - topStartY, 1.0), 0.0, 1.0);
        top = f * f * (3.0 - 2.0 * f);
    }
    float bottom = 0.0;
    if (bottomEndY > bottomStartY) {
        float f = clamp((y - bottomStartY) / max(bottomEndY - bottomStartY, 1.0), 0.0, 1.0);
        bottom = f * f * (3.0 - 2.0 * f);
    }
    return max(top, bottom);
}

float4 blurV(float2 coord, float radius) {
    if (radius <= 0.001) {
        return content.eval(coord);
    }

    float4 result = content.eval(coord);
    float stepDist = radius / 10.0;

    for (float k = 1.0; k <= 10.0; k += 1.0) {
        float weight = exp(-k * k * 0.03462604);
        float2 offset = float2(0.0, k * stepDist);
        float2 coord1 = clamp(coord - offset, crop.xy, crop.zw);
        float2 coord2 = clamp(coord + offset, crop.xy, crop.zw);
        result += (content.eval(coord1) + content.eval(coord2)) * weight;
    }

    return result / 9.47198;
}

half4 main(float2 coord) {
    float radius = blurRadius * getIntensity(coord.y);
    return half4(blurV(coord, radius));
}
"""

@Composable
fun Modifier.lyricsProgressiveBlur(
    topStartFraction: Float = 0f,
    topEndFraction: Float,
    bottomStartFraction: Float,
    bottomEndFraction: Float = 1f,
    maxRadius: Dp = 8.dp,
    enabled: Boolean = true,
): Modifier {
    if (!enabled || Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) {
        return this
    }
    return lyricsProgressiveBlurTiramisu(
        topStartFraction = topStartFraction,
        topEndFraction = topEndFraction,
        bottomStartFraction = bottomStartFraction,
        bottomEndFraction = bottomEndFraction,
        maxRadius = maxRadius,
    )
}

@RequiresApi(Build.VERSION_CODES.TIRAMISU)
@Composable
private fun Modifier.lyricsProgressiveBlurTiramisu(
    topStartFraction: Float,
    topEndFraction: Float,
    bottomStartFraction: Float,
    bottomEndFraction: Float,
    maxRadius: Dp,
): Modifier {
    val density = LocalDensity.current
    val shaderH = remember { runCatching { RuntimeShader(PROGRESSIVE_BLUR_VERTICAL_H_SKSL) }.getOrNull() }
    val shaderV = remember { runCatching { RuntimeShader(PROGRESSIVE_BLUR_VERTICAL_V_SKSL) }.getOrNull() }
    if (shaderH == null || shaderV == null) {
        return this
    }

    return this.graphicsLayer {
        val w = size.width
        val h = size.height
        if (w > 1f && h > 1f) {
            val maxRadiusPx = with(density) { maxRadius.toPx() }
            val topStartY = h * topStartFraction
            val topEndY = h * topEndFraction
            val bottomStartY = h * bottomStartFraction
            val bottomEndY = h * bottomEndFraction

            shaderH.setFloatUniform("blurRadius", maxRadiusPx)
            shaderH.setFloatUniform("crop", 0f, 0f, w, h)
            shaderH.setFloatUniform("topStartY", topStartY)
            shaderH.setFloatUniform("topEndY", topEndY)
            shaderH.setFloatUniform("bottomStartY", bottomStartY)
            shaderH.setFloatUniform("bottomEndY", bottomEndY)

            val effectH = RenderEffect.createRuntimeShaderEffect(shaderH, "content")

            shaderV.setFloatUniform("blurRadius", maxRadiusPx)
            shaderV.setFloatUniform("crop", 0f, 0f, w, h)
            shaderV.setFloatUniform("topStartY", topStartY)
            shaderV.setFloatUniform("topEndY", topEndY)
            shaderV.setFloatUniform("bottomStartY", bottomStartY)
            shaderV.setFloatUniform("bottomEndY", bottomEndY)

            val effectV = RenderEffect.createRuntimeShaderEffect(shaderV, "content")
            renderEffect = RenderEffect.createChainEffect(effectV, effectH).asComposeRenderEffect()
            clip = true
        }
    }
}
