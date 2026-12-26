package io.github.artcraftandroid.filmcraft.ui.editor

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.artcraftandroid.filmcraft.core.ClipInfo
import io.github.artcraftandroid.filmcraft.ui.Fc
import kotlin.math.hypot

private fun rustInterp(name: String): String = when (name) {
    "Linear" -> "linear"
    "Smooth", "InOut", "QuadIn", "QuadOut", "QuartIn", "QuartOut", "CircIn", "CircOut" -> "autoBezier"
    "In" -> "easeIn"
    "Out" -> "easeOut"
    "Hold" -> "hold"
    "BackIn", "BackOut" -> "bezier"
    else -> "linear"
}

@Composable
fun CurvePanel(ed: EditorController, clip: ClipInfo, close: () -> Unit, modifier: Modifier = Modifier) {
    val marks = ed.keyframeMarks.filter { it.first == clip.id }.map { it.second }.sorted()
    Column(modifier.fillMaxWidth().background(Fc.Raised).padding(14.dp)) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Text("Curve", color = Fc.Title, fontSize = 18.sp, modifier = Modifier.weight(1f))
            Text("✕", color = Fc.Title, fontSize = 18.sp,
                modifier = Modifier.clip(RoundedCornerShape(8.dp)).clickable { close() }.padding(8.dp))
        }
        if (marks.size < 2) {
            Text("Añade dos keyframes en este clip para editar la curva entre ellos.",
                color = Fc.Title, fontSize = 13.sp, modifier = Modifier.padding(vertical = 24.dp))
            return@Column
        }
        val mediaPh = (ed.playhead - clip.start).coerceIn(0L, clip.duration)
        val i = marks.indexOfLast { it <= mediaPh }.coerceIn(0, marks.size - 2)
        val key = clip.id to marks[i]
        val span = (marks[i + 1] - marks[i]).coerceAtLeast(1L)
        val u = ((mediaPh - marks[i]).toFloat() / span).coerceIn(0f, 1f)
        var curve by remember(key) { mutableStateOf(ed.segmentCurves[key] ?: MotionCurves.LINEAR) }
        val activeName = MotionCurves.nameOf(curve)

        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            MotionCurves.PRESETS.forEach { (name, preset) ->
                val on = name == activeName
                Column(horizontalAlignment = Alignment.CenterHorizontally,
                    modifier = Modifier.width(72.dp).clip(RoundedCornerShape(10.dp))
                        .background(if (on) Fc.Accent.copy(alpha = 0.18f) else Fc.Black)
                        .border(1.dp, if (on) Fc.Accent else Fc.Divider, RoundedCornerShape(10.dp))
                        .clickable {
                            curve = preset
                            ed.segmentCurves[key] = preset
                            ed.applyKeyframeInterpolation(clip.id, marks[i], rustInterp(name))
                            ed.saveKeyframesSoon()
                        }.padding(6.dp)) {
                    Canvas(Modifier.fillMaxWidth().height(36.dp)) {
                        val p = Path()
                        for (k in 0..40) {
                            val t = k / 40f
                            val x = t * size.width
                            val y = size.height - preset.at(t) * size.height
                            if (k == 0) p.moveTo(x, y) else p.lineTo(x, y)
                        }
                        drawPath(p, if (on) Fc.Accent else Fc.Title, style = Stroke(2f))
                    }
                    Text(name, color = Fc.Title, fontSize = 10.sp, maxLines = 1)
                }
            }
        }

        var selPt by remember(key) { mutableStateOf(-1) }
        val curState by rememberUpdatedState(curve)

        Box(Modifier.fillMaxWidth().height(150.dp).background(Fc.Black)
            .border(1.dp, Fc.Divider, RoundedCornerShape(8.dp))) {
            Canvas(Modifier.fillMaxSize()
                .pointerInput(key) {
                    val pad = 12.dp.toPx()
                    fun tx(v: Float) = pad + v * (size.width - 2 * pad)
                    fun ty(v: Float) = size.height - pad - v * (size.height - 2 * pad)
                    detectTapGestures { o ->
                        val pts = curState.pts
                        val j = pts.indices.minByOrNull { hypot(o.x - tx(pts[it].first), o.y - ty(pts[it].second)) } ?: -1
                        if (j in 1 until pts.size - 1) {
                            selPt = j
                        } else {
                            val x = ((o.x - pad) / (size.width - 2 * pad)).coerceIn(0.05f, 0.95f)
                            val y = ((size.height - pad - o.y) / (size.height - 2 * pad)).coerceIn(0f, 1f)
                            val np = (pts + (x to y)).sortedBy { it.first }
                            curve = MotionCurve(np)
                            ed.segmentCurves[key] = curve
                            ed.saveKeyframesSoon()
                            selPt = np.indexOfFirst { it.first == x }
                        }
                    }
                }
                .pointerInput(key) {
                    val pad = 12.dp.toPx()
                    fun tx(v: Float) = pad + v * (size.width - 2 * pad)
                    fun ty(v: Float) = size.height - pad - v * (size.height - 2 * pad)
                    var held = -1
                    detectDragGestures(onDragStart = { o ->
                        val pts = curState.pts
                        val j = (1 until pts.size - 1).minByOrNull { hypot(o.x - tx(pts[it].first), o.y - ty(pts[it].second)) }
                        held = if (j != null && hypot(o.x - tx(pts[j].first), o.y - ty(pts[j].second)) < 32.dp.toPx()) j else -1
                        selPt = held
                    }, onDragEnd = { held = -1 }, onDragCancel = { held = -1 }) { ch, _ ->
                        ch.consume()
                        if (held < 0) return@detectDragGestures
                        val pts = curState.pts
                        val nx = ((ch.position.x - pad) / (size.width - 2 * pad))
                            .coerceIn(pts[held - 1].first + 0.02f, pts[held + 1].first - 0.02f)
                        val ny = ((size.height - pad - ch.position.y) / (size.height - 2 * pad)).coerceIn(0f, 1f)
                        val np = pts.mapIndexed { idx, q -> if (idx == held) nx to ny else q }
                        curve = MotionCurve(np)
                        ed.segmentCurves[key] = curve
                        ed.saveKeyframesSoon()
                    }
                }) {
                val pad = 12.dp.toPx()
                fun tx(v: Float) = pad + v * (size.width - 2 * pad)
                fun ty(v: Float) = size.height - pad - v * (size.height - 2 * pad)
                val p = Path()
                for (k in 0..120) {
                    val t = k / 120f
                    val x = tx(t)
                    val y = ty(curve.at(t))
                    if (k == 0) p.moveTo(x, y) else p.lineTo(x, y)
                }
                drawPath(p, Fc.Accent, style = Stroke(2.5f))
                drawLine(Color.White.copy(alpha = 0.35f), Offset(tx(u), 0f), Offset(tx(u), size.height), 1.5f)
                drawCircle(Color.White, radius = 4.dp.toPx(), center = Offset(tx(u), ty(curve.at(u))))
                curve.pts.forEachIndexed { idx, (px, py) ->
                    val isSel = idx == selPt
                    drawCircle(
                        color = if (isSel) Fc.Accent else Color.White,
                        radius = (if (isSel) 6.dp else 4.dp).toPx(),
                        center = Offset(tx(px), ty(py))
                    )
                }
            }
        }
        Spacer(Modifier.height(8.dp))
        Text("Segmento ${i + 1}/${marks.size - 1} · ${activeName ?: "Custom"} (arrastra o toca para editar)",
            color = Fc.Title, fontSize = 11.sp)
    }
}
