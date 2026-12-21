package cloud.mashallow.radar.core

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update

/**
 * Placeholder until crates/radar-ffi bindings land. Holds navigation
 * and settings echoes only; it invents no server data and performs
 * no network or submission work. Replace with the uniffi-backed
 * implementation behind [RadarCore] without touching the UI.
 */
class StubRadarCore(initialServerUrl: String, hasToken: Boolean) : RadarCore {
    private val _state = MutableStateFlow(
        RadarViewModel(settings = SettingsVm(serverUrl = initialServerUrl, hasToken = hasToken)),
    )
    override val state: StateFlow<RadarViewModel> = _state.asStateFlow()

    override fun dispatch(event: RadarEvent) {
        when (event) {
            is RadarEvent.SelectTab -> _state.update { it.copy(tab = event.tab) }
            is RadarEvent.SaveSettings -> _state.update {
                it.copy(
                    settings = SettingsVm(
                        serverUrl = event.serverUrl,
                        hasToken = event.token != null || it.settings.hasToken,
                    ),
                )
            }
            // Refresh / open / approve / queue need the real core;
            // surface that honestly instead of faking a result.
            else -> _state.update {
                it.copy(error = "Core not connected yet (radar-ffi pending).")
            }
        }
    }
}
