package io.github.artcraftandroid.filmcraft.ui.editor

import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.pow
import kotlin.math.sqrt

data class MotionCurve(val pts: List<Pair<Float, Float>>) {
    private val slope: FloatArray by lazy { computeSlopes() }

    private fun computeSlopes(): FloatArray {
        val n = pts.size
        val m = FloatArray(n)
        if (n < 2) return m
        val h = FloatArray(n - 1) { (pts[it + 1].first - pts[it].first).coerceAtLeast(1e-4f) }
        val sec = FloatArray(n - 1) { (pts[it + 1].second - pts[it].second) / h[it] }
        if (n == 2) {
            m[0] = sec[0]
            m[1] = sec[0]
            return m
        }
        for (i in 1 until n - 1) {
            m[i] = if (sec[i - 1] * sec[i] <= 0f) 0f else {
                val a = 2f * h[i] + h[i - 1]
                val b = h[i] + 2f * h[i - 1]
                (a + b) / (a / sec[i - 1] + b / sec[i])
            }
        }
        m[0] = edge(h[0], h[1], sec[0], sec[1])
        m[n - 1] = edge(h[n - 2], h[n - 3], sec[n - 2], sec[n - 3])
        return m
    }

    private fun edge(h0: Float, h1: Float, s0: Float, s1: Float): Float {
        var v = ((2f * h0 + h1) * s0 - h0 * s1) / (h0 + h1)
        if (v * s0 <= 0f) v = 0f else if (s0 * s1 < 0f && abs(v) > abs(3f * s0)) v = 3f * s0
        return v
    }

    fun at(t: Float): Float {
        val x = t.coerceIn(0f, 1f)
        if (pts.size < 2) return x
        val i = pts.indexOfLast { it.first <= x }.coerceIn(0, pts.size - 2)
        val (x0, y0) = pts[i]
        val (x1, y1) = pts[i + 1]
        val h = (x1 - x0).coerceAtLeast(1e-4f)
        val s = ((x - x0) / h).coerceIn(0f, 1f)
        val s2 = s * s
        val s3 = s2 * s
        return ((2 * s3 - 3 * s2 + 1) * y0 + (s3 - 2 * s2 + s) * h * slope[i] +
            (-2 * s3 + 3 * s2) * y1 + (s3 - s2) * h * slope[i + 1]).coerceIn(0f, 1f)
    }
}

object MotionCurves {
    val LINEAR = MotionCurve(listOf(0f to 0f, 1f to 1f))
    private fun of(f: (Float) -> Float) = MotionCurve((0..32).map { val t = it / 32f; t to f(t).coerceIn(0f, 1f) })
    private fun out(f: (Float) -> Float): (Float) -> Float = { 1f - f(1f - it) }
    private fun inOut(f: (Float) -> Float): (Float) -> Float = { if (it < .5f) f(2f * it) / 2f else 1f - f(2f * (1f - it)) / 2f }
    private val sine = { t: Float -> 1f - cos(t * Math.PI.toFloat() / 2f) }
    private val quad = { t: Float -> t * t }
    private val cubic = { t: Float -> t * t * t }
    private val quart = { t: Float -> t.pow(4) }
    private val circ = { t: Float -> 1f - sqrt((1f - t * t).coerceAtLeast(0f)) }
    private val back = { t: Float -> val c = 1.70158f; (c + 1f) * t * t * t - c * t * t }

    val PRESETS: List<Pair<String, MotionCurve>> = listOf(
        "Linear" to LINEAR,
        "Smooth" to of(inOut(sine)),
        "In" to of(cubic), "Out" to of(out(cubic)), "InOut" to of(inOut(cubic)),
        "QuadIn" to of(quad), "QuadOut" to of(out(quad)),
        "QuartIn" to of(quart), "QuartOut" to of(out(quart)),
        "CircIn" to of(circ), "CircOut" to of(out(circ)),
        "BackIn" to of(back), "BackOut" to of(out(back)),
        "Hold" to MotionCurve(listOf(0f to 0f, 0.98f to 0f, 1f to 1f)),
    )
    fun nameOf(c: MotionCurve): String? = PRESETS.firstOrNull { it.second == c }?.first

    /** Mapea un preset al nombre que acepta el motor Rust (7 tipos fijos). */
    fun toEngineName(c: MotionCurve): String {
        val name = nameOf(c) ?: return "bezier"
        return when {
            name == "Linear" -> "linear"
            name == "Hold" -> "hold"
            name.endsWith("In") -> "easeIn"
            name.endsWith("Out") -> "easeOut"
            else -> "bezier"
        }
    }
}
