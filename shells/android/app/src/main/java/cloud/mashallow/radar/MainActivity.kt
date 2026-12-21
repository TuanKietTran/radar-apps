package cloud.mashallow.radar

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import cloud.mashallow.radar.core.RadarCore
import cloud.mashallow.radar.core.RadarEvent
import cloud.mashallow.radar.core.StubRadarCore
import cloud.mashallow.radar.data.TokenStore
import cloud.mashallow.radar.ui.RadarApp
import cloud.mashallow.radar.ui.RadarTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val tokenStore = TokenStore(applicationContext)
        val serverUrl = tokenStore.serverUrl ?: BuildConfig.DEFAULT_SERVER_URL
        // TODO(core): swap StubRadarCore for the uniffi-backed core
        // from crates/radar-ffi once apps-core lands its skeleton.
        val core: RadarCore = StubRadarCore(serverUrl, tokenStore.hasToken)
        setContent {
            RadarTheme {
                val vm by core.state.collectAsState()
                RadarApp(vm) { event ->
                    if (event is RadarEvent.SaveSettings) {
                        tokenStore.serverUrl = event.serverUrl
                        event.token?.let(tokenStore::saveToken)
                    }
                    core.dispatch(event)
                }
            }
        }
    }
}
