package cloud.mashallow.radar.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Dashboard
import androidx.compose.material.icons.filled.Description
import androidx.compose.material.icons.filled.Outbox
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Work
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import cloud.mashallow.radar.core.RadarEvent
import cloud.mashallow.radar.core.RadarViewModel
import cloud.mashallow.radar.core.Tab

private data class TabSpec(val tab: Tab, val label: String, val icon: ImageVector)

private val Tabs = listOf(
    TabSpec(Tab.Overview, "Overview", Icons.Filled.Dashboard),
    TabSpec(Tab.Opportunities, "Jobs", Icons.Filled.Work),
    TabSpec(Tab.Matches, "Matches", Icons.Filled.CheckCircle),
    TabSpec(Tab.Proposals, "Proposals", Icons.Filled.Description),
    TabSpec(Tab.Outbox, "Outbox", Icons.Filled.Outbox),
    TabSpec(Tab.Settings, "Settings", Icons.Filled.Settings),
)

/**
 * Shell UI only: renders the core view model, forwards events.
 * No business logic, no network, no direct submission path;
 * approve/queue go through the core and the server send gate.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun RadarApp(vm: RadarViewModel, dispatch: (RadarEvent) -> Unit) {
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("Radar") },
                actions = {
                    TextButton(onClick = { dispatch(RadarEvent.Refresh) }) { Text("Refresh") }
                },
            )
        },
        bottomBar = {
            NavigationBar {
                Tabs.forEach { spec ->
                    NavigationBarItem(
                        selected = vm.tab == spec.tab,
                        onClick = { dispatch(RadarEvent.SelectTab(spec.tab)) },
                        icon = { Icon(spec.icon, contentDescription = spec.label) },
                        label = { Text(spec.label) },
                    )
                }
            }
        },
    ) { padding ->
        Column(Modifier.fillMaxSize().padding(padding)) {
            if (vm.loading) CircularProgressIndicator(Modifier.padding(16.dp))
            vm.error?.let {
                Text(it, color = MaterialTheme.colorScheme.error, modifier = Modifier.padding(16.dp))
            }
            when (vm.tab) {
                Tab.Overview -> OverviewScreen(vm)
                Tab.Opportunities -> ListScreen(
                    empty = "No opportunities loaded.",
                    rows = vm.opportunities.map { Triple(it.title, it.company, it.statusLabel) },
                )
                Tab.Matches -> ListScreen(
                    empty = "No matches loaded.",
                    rows = vm.matches.map { Triple(it.title, it.company, it.scoreLabel ?: "") },
                )
                Tab.Proposals -> ProposalsScreen(vm, dispatch)
                Tab.Outbox -> ListScreen(
                    empty = "Outbox is empty.",
                    rows = vm.outbox.map { Triple(it.title, it.company, it.statusLabel) },
                )
                Tab.Settings -> SettingsScreen(vm, dispatch)
            }
        }
    }
}

@Composable
private fun OverviewScreen(vm: RadarViewModel) {
    val o = vm.overview
    Column(
        Modifier.fillMaxSize().padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        CountCard("Opportunities", o.opportunityCount)
        CountCard("Matches", o.matchCount)
        CountCard("Proposals", o.proposalCount)
        CountCard("Queued", o.queuedCount)
        o.lastSyncLabel?.let { Text("Last sync: $it", style = MaterialTheme.typography.bodySmall) }
    }
}

@Composable
private fun CountCard(label: String, count: Int?) {
    Card(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(16.dp)) {
            Text(label, style = MaterialTheme.typography.labelMedium)
            Text(count?.toString() ?: "-", style = MaterialTheme.typography.headlineMedium)
        }
    }
}

@Composable
private fun ListScreen(empty: String, rows: List<Triple<String, String, String>>) {
    if (rows.isEmpty()) {
        Text(empty, Modifier.padding(16.dp))
        return
    }
    LazyColumn(
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items(rows) { (title, company, status) ->
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(16.dp)) {
                    Text(title, style = MaterialTheme.typography.titleMedium)
                    Text(company, style = MaterialTheme.typography.bodyMedium)
                    if (status.isNotEmpty()) Text(status, style = MaterialTheme.typography.bodySmall)
                }
            }
        }
    }
}

@Composable
private fun ProposalsScreen(vm: RadarViewModel, dispatch: (RadarEvent) -> Unit) {
    if (vm.proposals.isEmpty()) {
        Text("No proposals loaded.", Modifier.padding(16.dp))
        return
    }
    LazyColumn(
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items(vm.proposals, key = { it.id }) { proposal ->
            Card(Modifier.fillMaxWidth()) {
                Column(
                    Modifier.padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Text(proposal.title, style = MaterialTheme.typography.titleMedium)
                    Text(proposal.company, style = MaterialTheme.typography.bodyMedium)
                    Text(proposal.statusLabel, style = MaterialTheme.typography.bodySmall)
                    if (proposal.canApprove) {
                        OutlinedButton(onClick = { dispatch(RadarEvent.ApproveProposal(proposal.id)) }) {
                            Text("Approve")
                        }
                    }
                    if (proposal.canQueue) {
                        Button(onClick = { dispatch(RadarEvent.QueueSubmission(proposal.id)) }) {
                            Text("Queue via server")
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SettingsScreen(vm: RadarViewModel, dispatch: (RadarEvent) -> Unit) {
    var serverUrl by remember(vm.settings.serverUrl) { mutableStateOf(vm.settings.serverUrl) }
    var token by remember { mutableStateOf("") }
    Column(
        Modifier.fillMaxSize().padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        OutlinedTextField(
            value = serverUrl,
            onValueChange = { serverUrl = it },
            label = { Text("Radar server URL") },
            singleLine = true,
            modifier = Modifier.fillMaxWidth(),
        )
        OutlinedTextField(
            value = token,
            onValueChange = { token = it },
            label = { Text(if (vm.settings.hasToken) "Bearer token (saved)" else "Bearer token") },
            singleLine = true,
            visualTransformation = PasswordVisualTransformation(),
            modifier = Modifier.fillMaxWidth(),
        )
        Button(onClick = {
            dispatch(RadarEvent.SaveSettings(serverUrl.trim(), token.ifEmpty { null }))
            token = ""
        }) { Text("Save") }
        Text(
            "Token is stored in the Android Keystore-backed encrypted store.",
            style = MaterialTheme.typography.bodySmall,
        )
    }
}
