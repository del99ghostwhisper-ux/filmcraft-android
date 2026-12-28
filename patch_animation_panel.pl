#!/usr/bin/env perl
use strict;
use warnings;

my $file = './apps/filmcraft-android/android/app/src/main/java/io/github/artcraftandroid/filmcraft/ui/editor/TextTools.kt';
open my $fh, '<', $file or die "No se pudo abrir $file: $!";
my $content = do { local $/; <$fh> };
close $fh;

# Definir los presets de animación (después de DRIFT_TEXT_PRESETS)
my $animation_presets = <<'ANIM';

private val ANIMATION_PRESETS = listOf(
    DriftTextPreset("wave", "Wave", "Hello World", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("pulse", "Pulse", "Pulse Me", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("breathe", "Breathe", "Breathe", "Inter", "Regular", 0xFFFFFFFFu),
    DriftTextPreset("float", "Float", "Floating", "Inter", "Medium", 0xFFFFFFFFu),
    DriftTextPreset("jitter", "Jitter", "Jittery", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("sway", "Sway", "Swaying", "Inter", "Regular", 0xFFFFFFFFu),
    DriftTextPreset("swing", "Swing", "Swinging", "Inter", "SemiBold", 0xFFFFFFFFu),
    DriftTextPreset("flicker", "Flicker", "Flicker", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("color_pulse", "Color Pulse", "Colorful", "Inter", "Bold", 0xFF00FF00u),
    DriftTextPreset("tracking_drift", "Tracking", "Drift Apart", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("slow_zoom", "Slow Zoom", "Zoom In", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("karaoke_pop", "Karaoke Pop", "Sing Along", "Inter", "Bold", 0xFFFFFFFFu),
    DriftTextPreset("karaoke_bounce", "Karaoke Bounce", "Bouncy", "Inter", "Bold", 0xFFFFFFFFu),
)
ANIM

# Insertar después de la línea que cierra DRIFT_TEXT_PRESETS (busca el cierre de listOf)
$content =~ s/(DriftTextPreset\("[^"]+",\s*"[^"]+",\s*"[^"]+",\s*"[^"]+",\s*"[^"]+",\s*0x[0-9A-Fa-f]+u\),?\s*\n\))/\1\n$animation_presets/;

# Reemplazar "Animation coming soon!" con el panel real
my $animation_panel = <<'PANEL';
StyleTab.Animation -> AnimationTab(ed, c, st) { s, merge -> update(s, merge) }
PANEL

$content =~ s/StyleTab\.Animation\s*->\s*Text\("Animation coming soon!",\s*style\s*=\s*FcType\.Body\)/$animation_panel/;

# Agregar la función AnimationTab al final del archivo (antes del último })
my $animation_tab_func = <<'FUNC';

@Composable
private fun AnimationTab(ed: EditorController, c: ClipInfo, st: TextStyle?, onUpdate: (TextStyle, Boolean) -> Unit) {
    var showAnimations by remember { mutableStateOf(false) }
    
    Column {
        Text("Animations", style = FcType.Title)
        LazyRow(
            modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            items(ANIMATION_PRESETS) { preset ->
                Card(
                    modifier = Modifier
                        .clickable {
                            // Aquí se aplicará el preset de animación
                            // ed.setTextStyle(c.id, newStyle, false)
                            showAnimations = true
                        }
                        .padding(8.dp)
                ) {
                    Column(modifier = Modifier.padding(12.dp)) {
                        Text(preset.label, style = FcType.Body)
                        Text(preset.sample, style = FcType.Caption)
                    }
                }
            }
        }
    }
}
FUNC

# Insertar antes del último cierre de llave del archivo
$content =~ s/(\n\}\s*$)/$animation_tab_func\1/;

open my $out, '>', $file or die "No se pudo escribir $file: $!";
print $out $content;
close $out;

print "✅ Panel de animaciones integrado en TextTools.kt\n";
