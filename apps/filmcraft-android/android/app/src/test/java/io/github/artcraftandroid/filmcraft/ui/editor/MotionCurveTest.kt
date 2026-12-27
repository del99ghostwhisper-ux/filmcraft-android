package io.github.artcraftandroid.filmcraft.ui.editor

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Pruebas del interpolador PCHIP y del mapeo al motor. */
class MotionCurveTest {
    private val EPS = 1e-3f

    @Test fun endpointsExactos() {
        for ((_, c) in MotionCurves.PRESETS) {
            assertEquals(0f, c.at(0f), EPS)
            assertEquals(1f, c.at(1f), EPS)
        }
    }

    @Test fun clampFueraDeRango() {
        val c = MotionCurves.PRESETS.first { it.first == "Cubic" }.second
        assertEquals(0f, c.at(-2f), EPS)
        assertEquals(1f, c.at(3f), EPS)
    }

    @Test fun presetsMonotonos() {
        for ((name, c) in MotionCurves.PRESETS) {
            if (name.startsWith("Stutter") || name.startsWith("Damp")) continue
            var prev = -1f
            for (i in 0..200) {
                val v = c.at(i / 200f)
                assertTrue("$name baja en t=$i", v >= prev - 1e-4f)
                prev = v
            }
        }
    }

    @Test fun pasaPorSusPuntos() {
        val c = MotionCurve(listOf(0f to 0f, 0.4f to 0.9f, 1f to 1f))
        assertEquals(0.9f, c.at(0.4f), 1e-4f)
        val v = c.at(0.2f)
        assertTrue("intermedio fuera de rango: $v", v in -EPS..0.9f + EPS)
    }

    @Test fun sinOvershootEnDatosMonotonos() {
        val c = MotionCurve(listOf(0f to 0f, 0.5f to 0.8f, 1f to 1f))
        for (i in 0..100) {
            val v = c.at(i / 100f)
            assertTrue("overshoot: $v", v in -EPS..1f + EPS)
        }
    }

    @Test fun holdSeQuedaAbajo() {
        val h = MotionCurves.PRESETS.first { it.first == "Hold" }.second
        assertEquals(0f, h.at(0.5f), EPS)
        assertEquals(0f, h.at(0.9f), EPS)
        assertEquals(1f, h.at(1f), EPS)
    }

    @Test fun nombresDelMotor() {
        fun preset(n: String) = MotionCurves.PRESETS.first { it.first == n }.second
        assertEquals("linear", MotionCurves.toEngineName(MotionCurves.LINEAR))
        assertEquals("hold", MotionCurves.toEngineName(preset("Hold")))
        assertEquals("easein", MotionCurves.toEngineName(preset("CubicIn")))
        assertEquals("easeout", MotionCurves.toEngineName(preset("CubicOut")))
        assertEquals("bezier", MotionCurves.toEngineName(preset("Smooth")))
    }
}
