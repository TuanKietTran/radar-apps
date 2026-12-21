package cloud.mashallow.radar.core

import kotlinx.coroutines.flow.StateFlow

/**
 * Seam between the Compose shell and the Rust core.
 *
 * The real implementation wraps the generated uniffi bindings from
 * crates/radar-ffi (Crux app in crates/radar-core): shell events go in,
 * view models come out, effects (HTTP to the Radar server, storage)
 * are performed by the core/shell bridge, never by UI code.
 * Until apps-core lands that skeleton, [StubRadarCore] serves empty
 * view models so the shell compiles and navigates on its own.
 * Only the public API of the radar crates is consumed here.
 */
interface RadarCore {
    val state: StateFlow<RadarViewModel>
    fun dispatch(event: RadarEvent)
}

/** Events the shell may send. Mirrors the core Event enum. */
sealed interface RadarEvent {
    data object Refresh : RadarEvent
    data class SelectTab(val tab: Tab) : RadarEvent
    data class OpenOpportunity(val id: String) : RadarEvent
    data class ApproveProposal(val id: String) : RadarEvent
    data class QueueSubmission(val proposalId: String) : RadarEvent
    data class SaveSettings(val serverUrl: String, val token: String?) : RadarEvent
}

enum class Tab { Overview, Opportunities, Matches, Proposals, Outbox, Settings }

/**
 * Everything a screen renders, mirroring the core ViewModel.
 * Counts are nullable: null means unknown, never rendered as zero.
 */
data class RadarViewModel(
    val tab: Tab = Tab.Overview,
    val loading: Boolean = false,
    val error: String? = null,
    val overview: OverviewVm = OverviewVm(),
    val opportunities: List<OpportunityVm> = emptyList(),
    val matches: List<MatchVm> = emptyList(),
    val proposals: List<ProposalVm> = emptyList(),
    val outbox: List<OutboxItemVm> = emptyList(),
    val settings: SettingsVm = SettingsVm(),
)

data class OverviewVm(
    val opportunityCount: Int? = null,
    val matchCount: Int? = null,
    val proposalCount: Int? = null,
    val queuedCount: Int? = null,
    val lastSyncLabel: String? = null,
)

data class OpportunityVm(
    val id: String,
    val title: String,
    val company: String,
    val location: String? = null,
    val statusLabel: String,
)

data class MatchVm(
    val id: String,
    val title: String,
    val company: String,
    val scoreLabel: String? = null,
)

data class ProposalVm(
    val id: String,
    val title: String,
    val company: String,
    val statusLabel: String,
    val canApprove: Boolean = false,
    val canQueue: Boolean = false,
)

data class OutboxItemVm(
    val id: String,
    val title: String,
    val company: String,
    val statusLabel: String,
)

data class SettingsVm(
    val serverUrl: String = "",
    val hasToken: Boolean = false,
)
