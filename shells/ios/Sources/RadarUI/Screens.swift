#if canImport(SwiftUI)
import RadarBridge
import SwiftUI

struct OverviewView: View {
    @EnvironmentObject private var store: RadarStore
    var body: some View {
        NavigationStack {
            List {
                Section("Pipeline") {
                    LabeledContent("Opportunities", value: "\(store.viewModel.overview.opportunityCount)")
                    LabeledContent("Matches", value: "\(store.viewModel.overview.matchCount)")
                    LabeledContent("Proposals pending", value: "\(store.viewModel.overview.pendingProposalCount)")
                    LabeledContent("Submissions queued", value: "\(store.viewModel.overview.queuedSubmissionCount)")
                }
                if let lastSync = store.viewModel.overview.lastSyncDescription {
                    Section("Sync") { Text(lastSync).foregroundStyle(.secondary) }
                }
            }
            .overlay {
                LoadStateView(state: store.viewModel.overview.state, isEmpty: false,
                              emptyTitle: "", emptyMessage: "")
            }
            .navigationTitle("Overview")
            .refreshable { store.send(.refreshOverview) }
        }
    }
}

struct OpportunitiesView: View {
    @EnvironmentObject private var store: RadarStore
    var body: some View {
        NavigationStack {
            List(store.viewModel.opportunities) { item in
                VStack(alignment: .leading, spacing: 2) {
                    Text(item.title).font(.headline)
                    Text(item.company).foregroundStyle(.secondary)
                    HStack {
                        if let location = item.location { Text(location) }
                        Text(item.status)
                        if let score = item.score { Text(String(format: "%.0f", score)) }
                    }
                    .font(.caption).foregroundStyle(.secondary)
                }
                .swipeActions {
                    Button("Queue") { store.send(.queueSubmission(opportunityId: item.id)) }
                }
            }
            .overlay {
                LoadStateView(state: store.viewModel.opportunitiesState,
                              isEmpty: store.viewModel.opportunities.isEmpty,
                              emptyTitle: "No opportunities", emptyMessage: "Pull to refresh.")
            }
            .navigationTitle("Opportunities")
            .refreshable { store.send(.refreshOpportunities) }
        }
    }
}

struct MatchesView: View {
    @EnvironmentObject private var store: RadarStore
    var body: some View {
        NavigationStack {
            List(store.viewModel.matches) { item in
                VStack(alignment: .leading, spacing: 2) {
                    HStack {
                        Text(item.title).font(.headline)
                        Spacer()
                        Text(String(format: "%.0f", item.score)).font(.headline)
                    }
                    Text(item.company).foregroundStyle(.secondary)
                    ForEach(item.reasons, id: \.self) { reason in
                        Text(reason).font(.caption).foregroundStyle(.secondary)
                    }
                }
            }
            .overlay {
                LoadStateView(state: store.viewModel.matchesState,
                              isEmpty: store.viewModel.matches.isEmpty,
                              emptyTitle: "No matches", emptyMessage: "Pull to refresh.")
            }
            .navigationTitle("Matches")
            .refreshable { store.send(.refreshMatches) }
        }
    }
}

struct ProposalsView: View {
    @EnvironmentObject private var store: RadarStore
    var body: some View {
        NavigationStack {
            List(store.viewModel.proposals) { item in
                VStack(alignment: .leading, spacing: 4) {
                    Text(item.title).font(.headline)
                    Text(item.company).foregroundStyle(.secondary)
                    Text(item.summary).font(.callout)
                    HStack {
                        Text(item.status).font(.caption).foregroundStyle(.secondary)
                        Spacer()
                        Button("Reject", role: .destructive) { store.send(.rejectProposal(id: item.id)) }
                        Button("Approve") { store.send(.approveProposal(id: item.id)) }
                            .buttonStyle(.borderedProminent)
                    }
                }
            }
            .overlay {
                LoadStateView(state: store.viewModel.proposalsState,
                              isEmpty: store.viewModel.proposals.isEmpty,
                              emptyTitle: "No proposals", emptyMessage: "Pull to refresh.")
            }
            .navigationTitle("Proposals")
            .refreshable { store.send(.refreshProposals) }
        }
    }
}

struct SubmissionsView: View {
    @EnvironmentObject private var store: RadarStore
    var body: some View {
        NavigationStack {
            List(store.viewModel.submissions) { item in
                VStack(alignment: .leading, spacing: 2) {
                    Text(item.title).font(.headline)
                    Text(item.company).foregroundStyle(.secondary)
                    HStack {
                        Text(item.status)
                        if let queuedAt = item.queuedAtDescription { Text(queuedAt) }
                    }
                    .font(.caption).foregroundStyle(.secondary)
                }
                .swipeActions {
                    Button("Cancel", role: .destructive) { store.send(.cancelSubmission(id: item.id)) }
                }
            }
            .overlay {
                LoadStateView(state: store.viewModel.submissionsState,
                              isEmpty: store.viewModel.submissions.isEmpty,
                              emptyTitle: "Outbox empty", emptyMessage: "Queued submissions wait here for the server send gate.")
            }
            .navigationTitle("Outbox")
            .refreshable { store.send(.refreshSubmissions) }
        }
    }
}
#endif
