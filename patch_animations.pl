#!/usr/bin/env perl
use strict;
use warnings;

my $file = './apps/filmcraft-android/android/app/src/main/java/io/github/artcraftandroid/filmcraft/ui/editor/TextTools.kt';
open my $fh, '<', $file or die "No se pudo abrir $file: $!";
my $content = do { local $/; <$fh> };
close $fh;

# 1. Añadir los nuevos IDs a ENGINE_PRESETS
my $new_ids = '"wave", "pulse", "breathe", "float", "jitter", "sway", "swing", "flicker", "color_pulse", "tracking_drift", "slow_zoom", "karaoke_bounce",';
$content =~ s/(private val ENGINE_PRESETS = setOf\(\s*)/"$1$new_ids\n    /;

# 2. Añadir los nuevos DriftTextPreset después de karaoke_highlight
my $new_presets = <<'PRESETS';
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
PRESETS

$content =~ s/(DriftTextPreset\("karaoke_highlight"[^)]+\),\s*\n)/$1$new_presets/;

# 3. Reemplazar "Animation coming soon!" con el panel
my $animation_panel = <<'PANEL';
StyleTab.Animation -> AnimationPresetsTab(ed, c, st) { s, merge -> update(s, merge) }
PANEL

$content =~ s/StyleTab\.Animation\s*->\s*Text\("Animation coming soon!",\s*style\s*=\s*FcType\.Body\)/$animation_panel/;

# 4. Agregar la función AnimationPresetsTab antes del último }
my $animation_func = <<'FUNC';

@Composable
private fun AnimationPresetsTab(ed: EditorController, c: ClipInfo, st: TextStyle, apply: (TextStyle) -> Unit) {
    val animationIds = setOf(
        "wave", "pulse", "breathe", "float", "jitter", "sway", "swing",
        "flicker", "color_pulse", "tracking_drift", "slow_zoom",
        "karaoke_pop", "karaoke_highlight", "karaoke_bounce"
    )
    val animationPresets = DRIFT_TEXT_PRESETS.filter { it.id in animationIds }
    val nonePreset = DriftTextPreset("", "None", "", "Inter", "Regular", 0xFFFFFFFFu, null)
    val items = listOf(nonePreset to st) + animationPresets.map { preset ->
        preset to st
    }
    
    LazyRow(
        modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        items(items, key = { it.first.id.ifEmpty { "none" } }) { (preset, s) ->
            Card(
                modifier = Modifier
                    .clickable {
                        if (preset.id in animationIds) {
                            ed.applyTextPreset(c.id, preset.id)
                        } else {
                            apply(s)
                        }
                    }
                    .padding(4.dp)
            ) {
                Column(modifier = Modifier.padding(12.dp)) {
                    Text(preset.label, style = FcType.Body)
                    Text(preset.sample, style = FcType.Caption)
                }
            }
        }
    }
}
FUNC

$content =~ s/(\n\}\s*$)/$animation_func\1/;

open my $out, '>', $file or die "No se pudo escribir $file: $!";
print $out $content;
close $out;

print "✅ Panel de animaciones integrado\n";
