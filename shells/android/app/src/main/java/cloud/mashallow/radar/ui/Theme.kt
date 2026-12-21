package cloud.mashallow.radar.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

// Quiet triage console: graphite chrome, one amber accent.
private val Amber = Color(0xFFE0A43A)
private val DarkColors = darkColorScheme(
    primary = Amber,
    onPrimary = Color(0xFF1A1406),
    background = Color(0xFF111213),
    surface = Color(0xFF17181A),
    surfaceVariant = Color(0xFF1E1F22),
    onBackground = Color(0xFFE8E7E3),
    onSurface = Color(0xFFE8E7E3),
    onSurfaceVariant = Color(0xFFB0AFAA),
    outline = Color(0xFF2A2B2E),
)
private val LightColors = lightColorScheme(primary = Color(0xFF8A5E10))

@Composable
fun RadarTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = if (isSystemInDarkTheme()) DarkColors else LightColors,
        content = content,
    )
}
