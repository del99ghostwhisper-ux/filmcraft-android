package io.github.artcraftandroid.filmcraft.ui.editor

import android.content.ClipData
import android.content.Context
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
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextStyle as UiTextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.artcraftandroid.filmcraft.core.ClipInfo
import io.github.artcraftandroid.filmcraft.core.TextAlign
import io.github.artcraftandroid.filmcraft.core.TextStyle
import io.github.artcraftandroid.filmcraft.core.textPresets
import io.github.artcraftandroid.filmcraft.ui.Fc
import io.github.artcraftandroid.filmcraft.ui.FcDialog
import io.github.artcraftandroid.filmcraft.ui.FcIconButton
import io.github.artcraftandroid.filmcraft.ui.FcSize
import io.github.artcraftandroid.filmcraft.ui.FcSlider
import io.github.artcraftandroid.filmcraft.ui.FcType
import io.github.artcraftandroid.filmcraft.ui.GlyphIcon
import io.github.artcraftandroid.filmcraft.ui.Glyphs
import io.github.artcraftandroid.filmcraft.ui.Inter
import io.github.artcraftandroid.filmcraft.ui.LucideIcons
import io.github.artcraftandroid.filmcraft.ui.PanelAction
import io.github.artcraftandroid.filmcraft.ui.SelectChip
import io.github.artcraftandroid.filmcraft.ui.SliderRow
import io.github.artcraftandroid.filmcraft.ui.ToolPanel
import io.github.artcraftandroid.filmcraft.ui.glyph
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.widthIn



/** The strip on top of the keyboard where text is typed: a field and a round check. */
@Composable
fun TextInputStrip(ed: EditorController, panel: Panel.TextInput, modifier: Modifier = Modifier) {
    val initial = remember(panel) {
        when {
            panel.caption != null -> ed.timeline?.captions?.firstOrNull { it.id == panel.caption }?.text?.replace('\n', ' ')
            else -> panel.clip?.let { id -> ed.timeline?.lanes?.flatMap { it.clips }?.firstOrNull { it.id == id }?.text }
        }.orEmpty()
    }
    var text by remember(panel) { mutableStateOf(initial) }
    // new text shows on the preview while it is typed
    LaunchedEffect(text, panel) { ed.typing = if (panel.clip == null && panel.caption == null) text else "" }
    androidx.compose.runtime.DisposableEffect(panel) { onDispose { ed.typing = "" } }
    val focus = remember { FocusRequester() }
    val done = {
        val c = panel.clip
        val cap = panel.caption
        when {
            cap != null -> if (text != initial) ed.setCaptionText(cap, text)
            c == null -> ed.addText(text)
            text != initial -> ed.setText(c, text)
        }
        ed.panel = null
    }

    var showPresets by remember { mutableStateOf(false) }

    val clipInfo = remember(panel.clip, ed.timeline?.revision) {
        panel.clip?.let { id -> ed.timeline?.lanes?.flatMap { it.clips }?.firstOrNull { it.id == id } }
    }
    val loadedStyle by produceState<TextStyle?>(null, clipInfo?.id, ed.timeline?.revision) {
        if (clipInfo != null) value = ed.textStyle(clipInfo.id)
    }
    var clipStyle by remember(clipInfo?.id) { mutableStateOf<TextStyle?>(null) }
    LaunchedEffect(loadedStyle) { if (loadedStyle != null) clipStyle = loadedStyle }
    val st = clipStyle

    Column(
        modifier
            .fillMaxWidth()
            .imePadding()
            .padding(horizontal = FcSize.PanelInset)
            .clip(RoundedCornerShape(topStart = 16.dp, topEnd = 16.dp))
            .background(Fc.Panel)
            .padding(12.dp)
            .testTag("text_input_field"),
    ) {
        if (showPresets && clipInfo != null && st != null) {
            Box(Modifier.fillMaxWidth().height(252.dp)) {
                PresetsTab(ed, clipInfo, st) { newStyle ->
                    clipStyle = newStyle
                    ed.setTextStyle(clipInfo.id, newStyle, false)
                }
            }
            HorizontalDivider(color = Fc.Divider, thickness = 1.dp)
            Spacer(Modifier.height(8.dp))
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Box(
                modifier = Modifier
                    .height(48.dp)
                    .widthIn(min = 72.dp)
                    .offset(y = 5.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .background(Fc.Raised)
                    .clickable { showPresets = !showPresets },
                contentAlignment = Alignment.Center
            ) {
                Text(
                    "integrado",
                    style = FcType.Body,
                    color = Fc.Title,
                    maxLines = 1,
                    softWrap = false
                )
            }

            Spacer(Modifier.width(8.dp))

            BasicTextField(
                value = text,
                onValueChange = { text = it },
                textStyle = UiTextStyle(fontFamily = Inter, fontSize = 17.sp, color = Fc.Title),
                cursorBrush = SolidColor(Fc.Title),
                maxLines = 4,
                modifier = Modifier
                    .weight(1f)
                    .heightIn(min = 36.dp)
                    .border(1.dp, Fc.Divider, RoundedCornerShape(12.dp))
                    .padding(horizontal = 14.dp, vertical = 7.dp)
                    .focusRequester(focus),
            )

            Box(
                Modifier
                    .size(48.dp)
                    .clip(CircleShape)
                    .clickable(role = Role.Button) { done() }
                    .semantics { contentDescription = "Done" },
                contentAlignment = Alignment.Center,
            ) {
                Box(Modifier.size(32.dp).clip(CircleShape).background(Fc.Accent), contentAlignment = Alignment.Center) {
                    GlyphIcon(LucideIcons.Check.glyph(), Color.White, size = 18.dp)
                }
            }
        }
    }
    LaunchedEffect(panel) { runCatching { focus.requestFocus() } }
}
    

@Composable
private fun AnimationTab(ed: EditorController, c: ClipInfo, st: TextStyle, apply: (TextStyle, Boolean) -> Unit) {
    var mode by remember { mutableStateOf("entrada") }
    
    val entradaAnims = listOf(
        "fade_in" to "Fade in",
        "slide_down" to "Slide Down",
        "slide_left" to "Slide Left",
        "slide_right" to "Slide Right",
        "slide_up" to "Slide Up",
        "zoom_out" to "Zoom out",
        "zoom_in" to "Zoom in",
        "colour_wave" to "Colour wave",
        "wipe" to "Wipe",
        "drop_in" to "Drop in",
        "spin" to "Spin",
        "flip" to "Flip",
        "rain" to "Raining",
        "converge" to "Converge",
        "pop" to "Pop",
        "blur_in" to "Blur in",
        "typewriter" to "Typewriter",
        "rise" to "Rise",
        "bounce" to "Bounce",
        "fade_up" to "Fade up",
        "snap" to "Snap together",
        "rubber_stamp" to "Rubber stamp",
        "blur_word" to "Blur by word",
        "glitch" to "Glitch",
        "skew_slide" to "Skew slide",
        "squash_stretch" to "Squash & stretch",
        "flicker_on" to "Flicker on",
        "fast_lane" to "Fast lane",
        "boing" to "Boing",
        "open" to "OPEN"
    )
    
    val salidaAnims = listOf(
        "fade_out" to "Fade out",
        "slide_down_out" to "Slide Down",
        "slide_left_out" to "Slide Left",
        "slide_right_out" to "Slide Right",
        "slide_up_out" to "Slide Up",
        "zoom_out_out" to "Zoom out",
        "zoom_in_out" to "Zoom in",
        "colour_wave_out" to "Colour wave",
        "wipe_out" to "Wipe",
        "drop_out" to "Drop",
        "spin_out" to "Spin",
        "flip_out" to "Flip",
        "rain_out" to "Raining",
        "converge_out" to "Converge",
        "pop_out" to "Pop",
        "blur_out" to "Blur",
        "typewriter_out" to "Typewriter",
        "rise_out" to "Rise",
        "bounce_out" to "Bounce",
        "fade_up_out" to "Fade up",
        "snap_out" to "Snap",
        "rubber_stamp_out" to "Rubber stamp",
        "blur_word_out" to "Blur by word",
        "glitch_out" to "Glitch",
        "skew_slide_out" to "Skew slide",
        "squash_stretch_out" to "Squash & stretch",
        "flicker_on_out" to "Flicker on",
        "fast_lane_out" to "Fast lane",
        "boing_out" to "Boing",
        "open_out" to "OPEN"
    )
    
    val anims = if (mode == "entrada") entradaAnims else salidaAnims
    
    Column(modifier = Modifier.fillMaxWidth()) {
        Row(modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Box(modifier = Modifier.weight(1f).height(40.dp).clip(RoundedCornerShape(8.dp))
                .background(if (mode == "entrada") Fc.Accent else Fc.SliderOff)
                .clickable { mode = "entrada" },
                contentAlignment = Alignment.Center) {
                Text("Entrada", style = FcType.Label, color = Fc.Title)
            }
            Box(modifier = Modifier.weight(1f).height(40.dp).clip(RoundedCornerShape(8.dp))
                .background(if (mode == "salida") Fc.Accent else Fc.SliderOff)
                .clickable { mode = "salida" },
                contentAlignment = Alignment.Center) {
                Text("Salida", style = FcType.Label, color = Fc.Title)
            }
        }
        LazyVerticalGrid(columns = GridCells.Fixed(3),
            modifier = Modifier.fillMaxWidth().height(280.dp).padding(horizontal = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)) {
            items(anims) { (id, label) ->
                Box(modifier = Modifier.fillMaxWidth().height(52.dp)
                    .clip(RoundedCornerShape(10.dp)).background(Fc.SliderOff)
                    .clickable { val baseId = id.removeSuffix("_out"); if (baseId in ENGINE_PRESETS) ed.applyTextPreset(c.id, baseId) else apply(st, false) },
                    contentAlignment = Alignment.Center) {
                    Text(label, style = FcType.Label, color = Fc.Title, maxLines = 1)
                }
            }
        }
        Box(modifier = Modifier.fillMaxWidth().padding(12.dp).height(44.dp)
            .clip(RoundedCornerShape(10.dp)).background(Fc.SliderOff),
            contentAlignment = Alignment.Center) {
            Text("Importar...", style = FcType.Label, color = Fc.Title)
        }
    }
}
private enum class StyleTab(val label: String) {
    Font("Font"), Color("Color"), Layout("Layout"), Effects("Effects"), Animation("Animation") }

    
/** Text ▸ Style: presets, fonts, colours, alignment and width. */
@Composable
fun TextStylePanel(ed: EditorController, c: ClipInfo, close: () -> Unit, modifier: Modifier = Modifier) {
    var tab by remember { mutableStateOf(StyleTab.Font) }
    val loaded by produceState<TextStyle?>(null, c.id, ed.timeline?.revision) { value = ed.textStyle(c.id) }
    var style by remember(c.id) { mutableStateOf<TextStyle?>(null) }
    LaunchedEffect(loaded) { if (loaded != null) style = loaded }
    val st = style ?: return
    fun update(s: TextStyle, merge: Boolean = false) {
        style = s
        ed.setTextStyle(c.id, s, merge)
    }
    ToolPanel(
        "Style", close, modifier, tag = "text_style_panel",
        actions = { PanelAction(LucideIcons.CopyCheck.glyph(), "Apply to all", { ed.setTextStyle(c.id, st, false, all = true) }, tag = "text_style_action_apply_to_all") },
    ) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp)) {
            for (t in StyleTab.entries) {
                Column(
                    Modifier
                        .weight(1f)
                        .clickable(role = Role.Tab) { tab = t }
                        .testTag("text_style_tab_${t.name.lowercase()}")
                        .semantics { selected = tab == t },
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(t.label, style = FcType.Label, color = if (tab == t) Fc.Title else Fc.Detail, modifier = Modifier.padding(top = 6.dp, bottom = 10.dp))
                    Box(Modifier.width(48.dp).height(3.dp).clip(CircleShape).background(if (tab == t) Fc.Title else Color.Transparent))
                }
            }
        }
        HorizontalDivider(color = Fc.Divider, thickness = 1.dp)
        // the same height on every tab
        Box(Modifier.fillMaxWidth().height(252.dp)) {
            when (tab) {
               
                StyleTab.Font -> FontTab(ed, st) { update(it) }
                StyleTab.Color -> ColorTab(st) { s, merge -> update(s, merge) }
                StyleTab.Layout -> LayoutTab(st) { s, merge -> update(s, merge) }
                StyleTab.Effects -> Text("Effects coming soon!", style = FcType.Body)
                StyleTab.Animation -> AnimationTab(ed, c, st) { s, merge -> update(s, merge) }

                
            }
        }
    }
}

private data class DriftTextPreset(
    val id: String,
    val name: String,
    val sample: String,
    val font: String,
    val fontStyle: String,
    val color: UInt,
    val background: UInt? = null,
)

private val ENGINE_PRESETS = setOf(
    "wave", "pulse", "breathe", "float", "jitter", "sway", "swing", "flicker", "color_pulse", "tracking_drift", "slow_zoom", "karaoke_bounce",
    "impact", "pop", "neon", "hormozi", "one_word_colour", "word_background",
    "karaoke_pop", "karaoke_highlight", "comic", "fire", "bulky", "sticker", "glitch",
    "fade", "slide_down", "slide_up", "slide_left", "slide_right",
    "zoom_in", "zoom_out", "colour_wave", "wipe", "drop",
    "spin", "flip", "rain", "converge", "blur",
    "typewriter", "type_blur", "rise", "bounce", "fade_up",
    "snap", "rubber_stamp", "blur_word", "glitch", "skew_slide",
    "squash_stretch", "flicker", "focus", "open",
)

private val DRIFT_TEXT_PRESETS = listOf(
    DriftTextPreset("plain", "Plain", "Just text", "Inter", "Regular", 0xFFFFFFFFu),
    DriftTextPreset("bold", "Bold", "Just text", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("title", "Title", "Main Title", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("subtitle", "Subtitle", "A supporting line", "Inter", "Regular", 0xFFB8B8C0u),
    DriftTextPreset("lower_third", "Lower third", "Alex Rivera · Host", "Inter", "SemiBold", 0xFFFFFFFFu, 0xCC000000u),
    DriftTextPreset("caption", "Caption", "Watch until the end", "Inter", "Medium", 0xFFFFFFFFu, 0xCC000000u),
    DriftTextPreset("quote", "Quote", "Words worth keeping", "Serif", "Regular", 0xFFE5E5EAu),
    DriftTextPreset("impact", "Impact", "STOP SCROLLING", "Anton", "Regular", 0xFFFFE678u),
    DriftTextPreset("pop", "Pop", "Big news!", "Fredoka", "SemiBold", 0xFFFF6EC7u),
    DriftTextPreset("neon", "Neon", "NEON NIGHTS", "Bebas Neue", "Regular", 0xFFEBFFFFu),
    DriftTextPreset("handwritten", "Handwritten", "With love", "Cursive", "Medium", 0xFFFFFFFFu),
    DriftTextPreset("hormozi", "Hormozi", "Stop wasting time", "Anton", "Regular", 0xFFFFFFFFu),
    DriftTextPreset("one_word_colour", "One word colour", "Make every word count", "Montserrat", "ExtraBold", 0xFFFFFFFFu),
    DriftTextPreset("word_background", "Word background", "Highlight what matters", "Inter", "ExtraBold", 0xFFFFFFFFu),
    DriftTextPreset("sentence_background", "Sentence background", "Read this carefully", "Inter", "Bold", 0xFF000000u, 0xFFFFD60Au),
    DriftTextPreset("karaoke_pop", "Karaoke pop", "Sing along with me", "League Spartan", "Black", 0xFFFFFFFFu),
    DriftTextPreset("karaoke_highlight", "Karaoke highlight", "Follow the bouncing words", "Inter", "ExtraBold", 0xFFFFFFFFu),
    DriftTextPreset("wave", "Wave", "Riding the wave", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("pulse", "Pulse", "Pulse effect", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("breathe", "Breathe", "Breathing text", "Inter", "Regular", 0xFFFFFFFFu),
    DriftTextPreset("float", "Float", "Floating away", "Inter", "Medium", 0xFFFFFFFFu),
    DriftTextPreset("jitter", "Jitter", "Jittery motion", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("sway", "Sway", "Swaying gently", "Inter", "Regular", 0xFFFFFFFFu),
    DriftTextPreset("swing", "Swing", "Swinging high", "Inter", "SemiBold", 0xFFFFFFFFu),
    DriftTextPreset("flicker", "Flicker", "Flickering light", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("color_pulse", "Color Pulse", "Colorful pulse", "Inter", "Bold", 0xFF00FF00u),
    DriftTextPreset("tracking_drift", "Tracking Drift", "Letters drift apart", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("slow_zoom", "Slow Zoom", "Zooming in slowly", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("karaoke_bounce", "Karaoke Bounce", "Bouncy karaoke", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("mirage", "Mirage", "Soft and dreamy", "Serif", "Medium", 0xFFBF5AF2u, 0xFF1C0F2Eu),
    DriftTextPreset("underline", "Underline", "Underline this line", "Inter", "SemiBold", 0xFFFFFFFFu),
    DriftTextPreset("bulky", "Bulky", "Big first word", "Archivo Black", "Regular", 0xFFFFFFFFu, 0xEB000000u),
    DriftTextPreset("word_outline", "Word outline", "Outline every other word", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("gold", "Gold", "GOLD STANDARD", "Serif", "Bold", 0xFFFFD60Au, 0xFF1E1600u),
    DriftTextPreset("chrome", "Chrome", "CHROME", "Inter", "Black", 0xFFD0E0F0u, 0xFF20242Au),
    DriftTextPreset("retro_3d", "Retro 3D", "TOTALLY RAD", "Inter", "Black", 0xFFFF5A4Eu, 0xFF200808u),
    DriftTextPreset("glitch", "Glitch", "SIGNAL LOST", "DM Sans", "ExtraBold", 0xFFFFFFFFu),
    DriftTextPreset("comic", "Comic", "KAPOW!", "Fredoka", "Bold", 0xFFFFD640u),
    DriftTextPreset("fire", "Fire", "ON FIRE", "Anton", "Regular", 0xFFFFE678u),
    DriftTextPreset("ice", "Ice", "FROZEN", "Inter", "Bold", 0xFF9BE7FFu, 0xFF081C2Eu),
    DriftTextPreset("candy", "Candy", "Sweet treats", "Cursive", "Bold", 0xFFFF6EC7u, 0xFF24081Cu),
    DriftTextPreset("sticker", "Sticker", "Sticker!", "Plus Jakarta Sans", "ExtraBold", 0xFFFFFFFFu),
    DriftTextPreset("rainbow_wave", "Rainbow wave", "Taste the rainbow", "Inter", "Bold", 0xFFFFD60Au, 0xFF120A1Eu),
    DriftTextPreset("cinematic", "Cinematic", "THE BEGINNING", "Serif", "Regular", 0xFFE5E5EAu, 0xFF0A0A0Au),
    DriftTextPreset("shimmer", "Shimmer", "Shimmer", "Inter", "SemiBold", 0xFF64D2FFu, 0xFF101820u),
    DriftTextPreset("sketch", "Sketch", "Rough draft", "Monospace", "Medium", 0xFFE5E5EAu, 0xFF1A1A1Au),
    DriftTextPreset("editorial", "Editorial", "The quiet issue", "Serif", "Bold", 0xFFF5F5F7u, 0xFF121214u),
)

@Composable
@Suppress("UNUSED_PARAMETER")
private fun PresetsTab(ed: EditorController, c: ClipInfo, st: TextStyle, apply: (TextStyle) -> Unit) {
    val items = remember(st) {
        val nonePreset = DriftTextPreset("", "None", "", "Inter", "Regular", 0xFFFFFFFFu, null)
        val noneStyle = st.copy(color = 0xFFFFFFFFu, background = null)
        listOf(nonePreset to noneStyle) + DRIFT_TEXT_PRESETS.map { p ->
            p to st.copy(
                font = p.font,
                fontStyle = p.fontStyle,
                color = p.color,
                background = p.background,
            )
        }
    }

    // Estado de selección por ID (no por comparación de estilos)
    var selectedId by remember { mutableStateOf("") }

    LazyVerticalGrid(
        columns = GridCells.Fixed(3),
        modifier = Modifier.fillMaxWidth().padding(12.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        items(items, key = { it.first.id.ifEmpty { "none" } }) { (preset, s) ->
            val selected = preset.id == selectedId

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable(role = Role.RadioButton) {
                        selectedId = preset.id
                        if (preset.id in ENGINE_PRESETS) ed.applyTextPreset(c.id, preset.id) else apply(s)
                    }

                    .testTag("text_preset_${preset.id.ifEmpty { "none" }}"),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(56.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(Fc.SliderOff)
                        .then(if (selected) Modifier.border(2.dp, Color.White, RoundedCornerShape(10.dp)) else Modifier),
                    contentAlignment = Alignment.Center,
                ) {
                    if (preset.id.isEmpty()) {
                        GlyphIcon(LucideIcons.Ban.glyph(), Fc.Body, size = 22.dp)
                    } else {
                        val bg = preset.background?.let { Color(it.toInt()) }
                        val label = preset.sample.ifBlank { c.text.lines().firstOrNull().orEmpty().ifBlank { "Title" } }
                        Text(
                            label,
                            style = UiTextStyle(
                                fontFamily = familyFor(preset.font),
                                fontSize = 13.sp,
                                fontWeight = weightFor(preset.fontStyle),
                                color = Color(preset.color.toInt()),
                            ),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier
                                .padding(horizontal = 4.dp)
                                .then(if (bg != null) Modifier.background(bg, RoundedCornerShape(4.dp)) else Modifier)
                                .padding(horizontal = 5.dp, vertical = 2.dp),
                        )
                    }
                }
                Spacer(Modifier.height(4.dp))
                Text(
                    preset.name,
                    style = FcType.Label,
                    color = if (selected) Fc.Title else Fc.Detail,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}
fun familyFor(name: String): FontFamily = when {
    name.equals("Inter", ignoreCase = true) -> Inter
    name.contains("Mono", ignoreCase = true) -> FontFamily.Monospace
    name.contains("Serif", ignoreCase = true) && !name.contains("Sans", ignoreCase = true) -> FontFamily.Serif
    name.contains("Cursive", ignoreCase = true) || name.contains("Script", ignoreCase = true) -> FontFamily.Cursive
    else -> runCatching { FontFamily(android.graphics.Typeface.create(name, android.graphics.Typeface.NORMAL)) }.getOrDefault(FontFamily.SansSerif)
}

fun weightFor(style: String): FontWeight = when {
    style.contains("Black", true) -> FontWeight.Black
    style.contains("ExtraBold", true) -> FontWeight.ExtraBold
    style.contains("SemiBold", true) -> FontWeight.SemiBold
    style.contains("Bold", true) -> FontWeight.Bold
    style.contains("Medium", true) -> FontWeight.Medium
    style.contains("Light", true) -> FontWeight.Light
    else -> FontWeight.Normal
}

@Composable
private fun FontTab(ed: EditorController, st: TextStyle, apply: (TextStyle) -> Unit) {
    val fonts by produceState<List<String>>(emptyList()) { value = runCatching { ed.engine.command { fonts() } }.getOrDefault(listOf("Inter")) }
    var query by remember { mutableStateOf("") }
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
        Row(
            Modifier.fillMaxWidth().padding(vertical = 12.dp).height(44.dp).clip(CircleShape).border(1.dp, Fc.Divider, CircleShape).padding(horizontal = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlyphIcon(LucideIcons.Search.glyph(), Fc.Detail, size = 20.dp)
            Spacer(Modifier.width(8.dp))
            Box(Modifier.weight(1f)) {
                if (query.isEmpty()) Text("Search fonts", style = FcType.Label, color = Fc.Detail)
                BasicTextField(query, { query = it }, singleLine = true, textStyle = UiTextStyle(fontFamily = Inter, fontSize = 16.sp, color = Fc.Title), cursorBrush = SolidColor(Fc.Title), modifier = Modifier.fillMaxWidth())
            }
        }
        LazyColumn(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            items(fonts.filter { query.isBlank() || it.contains(query.trim(), ignoreCase = true) }) { f ->
                val selected = f == st.font
                Box(
                    Modifier
                        .fillMaxWidth()
                        .height(52.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(if (selected) Fc.PillButton else Fc.Raised)
                        .clickable(role = Role.RadioButton) { apply(st.copy(font = f, fontStyle = "Regular")) }
                        .padding(horizontal = 16.dp),
                    contentAlignment = Alignment.CenterStart,
                ) {
                    Text(f, style = UiTextStyle(fontFamily = familyFor(f), fontSize = 20.sp, color = if (selected) Fc.Title else Fc.Body), maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }
}

/** The colours offered first. */
private val SWATCHES = longArrayOf(0xFFFFFFFF, 0xFF000000, 0xFFFF3B30, 0xFFFF8A00, 0xFFFFD60A, 0xFF34C759, 0xFF32D7F0)

/** Colours the user saved, kept across projects. */
private fun savedColors(ctx: Context): MutableList<Long> =
    ctx.getSharedPreferences("text", Context.MODE_PRIVATE).getString("colors", "").orEmpty().split(',').mapNotNull { it.toLongOrNull() }.toMutableList()

private fun storeColors(ctx: Context, colors: List<Long>) =
    ctx.getSharedPreferences("text", Context.MODE_PRIVATE).edit().putString("colors", colors.joinToString(",")).apply()

@Composable
private fun ColorTab(st: TextStyle, apply: (TextStyle, Boolean) -> Unit) {
    val ctx = LocalContext.current
    var background by remember { mutableStateOf(false) }
    val saved = remember { mutableStateListOf<Long>().apply { addAll(savedColors(ctx)) } }
    var picker by remember { mutableStateOf(false) }
    val current: Long? = if (background) st.background?.toLong()?.and(0xFFFFFFFFL) else st.color.toLong() and 0xFFFFFFFFL
    fun pick(argb: Long?) {
        val s = if (background) st.copy(background = argb?.let { (it and 0xFFFFFFFFL).toUInt() }) else st.copy(color = ((argb ?: 0xFFFFFFFFL) and 0xFFFFFFFFL).toUInt())
        apply(s, false)
    }
    val clipboard = LocalClipboardManager.current
    Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            SelectChip("Text", !background, { background = false }, tag = "text_style_color_target_chip_text")
            SelectChip("Background", background, { background = true }, tag = "text_style_color_target_chip_background")
        }
        Row(Modifier.horizontalScroll(rememberScrollState()).padding(start = 6.dp), horizontalArrangement = Arrangement.spacedBy(20.dp), verticalAlignment = Alignment.CenterVertically) {
            Swatch(null, false, glyphPicker = true) { picker = true }
            if (background) Swatch(null, current == null, none = true) { pick(null) }
            for (c in SWATCHES) Swatch(c, current == c) { pick(c) }
        }
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(
                Modifier.size(36.dp).clip(CircleShape).background(Fc.PillButton).clickable {
                    val c = current ?: return@clickable
                    if (c !in saved) {
                        saved.add(0, c)
                        storeColors(ctx, saved)
                    }
                }.semantics { contentDescription = "Save color" },
                contentAlignment = Alignment.Center,
            ) { GlyphIcon(LucideIcons.Plus.glyph(), Fc.Body, size = 20.dp) }
            for (c in saved) Swatch(c, current == c, onLongClick = { saved.remove(c); storeColors(ctx, saved) }) { pick(c) }
        }
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            // plain icons, no pills
            FcIconButton(LucideIcons.Copy.glyph(), "Copy hex color", { current?.let { clipboard.setText(AnnotatedString(hex(it))) } }, size = 40.dp, iconSize = 20.dp)
            FcIconButton(LucideIcons.ClipboardPaste.glyph(), "Paste hex color", {
                parseHex(clipboard.getText()?.text.orEmpty())?.let { pick(it) }
            }, size = 40.dp, iconSize = 20.dp)
            Text("Hex", style = FcType.Label, color = Fc.Detail)
            Box(Modifier.border(1.dp, Fc.Divider, RoundedCornerShape(12.dp)).padding(horizontal = 14.dp, vertical = 10.dp)) {
                Text(current?.let { hex(it) } ?: "None", style = FcType.Label, color = Fc.Title)
            }
        }
    }
    if (picker) {
        ColorPickerDialog(current ?: 0xFFFFFFFFL, onDismiss = { picker = false }) { c ->
            picker = false
            pick(c)
        }
    }
}

private fun hex(argb: Long) = "#%06X".format(argb and 0xFFFFFF)

private fun parseHex(s: String): Long? {
    val t = s.trim().removePrefix("#")
    if (t.length != 6) return null
    return t.toLongOrNull(16)?.let { 0xFF000000L or it }
}

@Composable
private fun Swatch(color: Long?, selected: Boolean, glyphPicker: Boolean = false, none: Boolean = false, onLongClick: (() -> Unit)? = null, onClick: () -> Unit) {
    Box(
        Modifier
            .size(36.dp)
            .then(if (selected) Modifier.border(2.dp, Color.White, CircleShape) else Modifier)
            .padding(4.dp)
            .clip(CircleShape)
            .then(if (color != null) Modifier.background(Color(color)) else Modifier)
            .pointerInput(onClick, onLongClick) { detectTapGestures(onTap = { onClick() }, onLongPress = { onLongClick?.invoke() }) }
            .semantics { this.selected = selected },
        contentAlignment = Alignment.Center,
    ) {
        when {
            glyphPicker -> GlyphIcon(Glyphs.ColorWheel, Color.White, size = 28.dp)
            none -> GlyphIcon(LucideIcons.Ban.glyph(), Fc.Body, size = 22.dp)
        }
    }
}


/** A simple colour picker: hue along a bar, saturation and brightness in a square. */
@Composable
private fun ColorPickerDialog(initial: Long, onDismiss: () -> Unit, onPick: (Long) -> Unit) {
    val hsv = remember { FloatArray(3).also { android.graphics.Color.colorToHSV(initial.toInt(), it) } }
    var hue by remember { mutableFloatStateOf(hsv[0]) }
    var sat by remember { mutableFloatStateOf(hsv[1]) }
    var value by remember { mutableFloatStateOf(hsv[2]) }
    var version by remember { mutableIntStateOf(0) }
    val color = android.graphics.Color.HSVToColor(floatArrayOf(hue, sat, value)).toLong() and 0xFFFFFFFFL
    FcDialog("Colors", "Use", { onPick(color) }, onDismiss) {
        Canvas(
            Modifier
                .fillMaxWidth()
                .aspectRatio(1.6f)
                .clip(RoundedCornerShape(12.dp))
                .pointerInput(Unit) { detectTapGestures { o -> sat = (o.x / size.width).coerceIn(0f, 1f); value = 1f - (o.y / size.height).coerceIn(0f, 1f); version++ } }
                .pointerInput(Unit) { detectDragGestures { c, _ -> sat = (c.position.x / size.width).coerceIn(0f, 1f); value = 1f - (c.position.y / size.height).coerceIn(0f, 1f); version++ } },
        ) {
            val base = Color(android.graphics.Color.HSVToColor(floatArrayOf(hue, 1f, 1f)))
            drawRect(Brush.horizontalGradient(listOf(Color.White, base)))
            drawRect(Brush.verticalGradient(listOf(Color.Transparent, Color.Black)))
            drawCircle(Color.White, 9.dp.toPx(), Offset(sat * size.width, (1 - value) * size.height), style = androidx.compose.ui.graphics.drawscope.Stroke(2.dp.toPx()))
        }
        Spacer(Modifier.height(16.dp))
        FcSlider(fraction = hue / 360f, onChange = { hue = it * 360f }, description = "Hue")
        Spacer(Modifier.height(8.dp))
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(32.dp).clip(CircleShape).background(Color(color)))
            Spacer(Modifier.width(12.dp))
            Text(hex(color), style = FcType.Label, color = Fc.Title)
        }
    }
    @Suppress("UNUSED_EXPRESSION") version
}


@Composable
private fun LayoutTab(st: TextStyle, apply: (TextStyle, Boolean) -> Unit) {
    var width by remember(st.width) { mutableFloatStateOf(st.width.toFloat()) }
    Column(Modifier.fillMaxWidth().padding(vertical = 12.dp)) {
        Text("Text alignment", style = FcType.Label, color = Fc.Secondary, modifier = Modifier.padding(horizontal = FcSize.PanelPadding))
        Spacer(Modifier.height(22.dp))
        Row(Modifier.fillMaxWidth().padding(horizontal = FcSize.PanelPadding), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            for ((align, glyph, label) in listOf(
                Triple(TextAlign.LEFT, LucideIcons.AlignLeft, "Align text left"),
                Triple(TextAlign.CENTER, LucideIcons.AlignCenter, "Align text center"),
                Triple(TextAlign.RIGHT, LucideIcons.AlignRight, "Align text right"),
            )) {
                val selected = st.align == align
                Box(
                    Modifier
                        .weight(1f)
                        .height(48.dp)
                        .clip(RoundedCornerShape(12.dp))
                        .background(if (selected) Fc.PillButton else Fc.Raised)
                        // the chosen one gets a white ring
                        .then(if (selected) Modifier.border(2.dp, Color.White, RoundedCornerShape(12.dp)) else Modifier)
                        .clickable(role = Role.RadioButton) { apply(st.copy(align = align), false) }
                        .semantics { contentDescription = label; this.selected = selected },
                    contentAlignment = Alignment.Center,
                ) { GlyphIcon(glyph.glyph(), if (selected) Fc.Title else Fc.Body) }
            }
        }
        Spacer(Modifier.height(32.dp))
        SliderRow("Text width", "") {
            Spacer(Modifier.height(8.dp))
            FcSlider(
                fraction = (width - 0.1f) / 0.9f,
                onChange = { f -> width = Math.round((0.1f + f * 0.9f) * 100) / 100f; apply(st.copy(width = width.toDouble()), true) },
                description = "Text width",
                tag = "text_style_layout_text_width_slider",
            )
        }
    }
}

@Suppress("unused")
private val unusedArgb = Color.White.toArgb()
@Suppress("unused")
private val unusedClip: ClipData? = null
