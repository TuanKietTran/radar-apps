import Foundation

// View models mirroring the radar-core (Crux) ViewModel. The shell only
// renders these and forwards events; all decisions live in the core.
// Field names track the core contract and will be replaced by the
// generated typegen types when crates/radar-ffi lands.

public enum LoadState: Equatable, Sendable {
    case idle
    case loading
    case loaded
    case failed(String)
}

public struct OverviewViewModel: Equatable, Sendable {
    public var state: LoadState = .idle
    public var opportunityCount: Int = 0
    public var matchCount: Int = 0
    public var pendingProposalCount: Int = 0
    public var queuedSubmissionCount: Int = 0
    public var lastSyncDescription: String? = nil
    public init() {}
}

public struct OpportunityViewModel: Equatable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let company: String
    public let location: String?
    public let score: Double?
    public let status: String
    public init(id: String, title: String, company: String, location: String?, score: Double?, status: String) {
        self.id = id; self.title = title; self.company = company
        self.location = location; self.score = score; self.status = status
    }
}

public struct MatchViewModel: Equatable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let company: String
    public let score: Double
    public let reasons: [String]
    public init(id: String, title: String, company: String, score: Double, reasons: [String]) {
        self.id = id; self.title = title; self.company = company
        self.score = score; self.reasons = reasons
    }
}

public struct ProposalViewModel: Equatable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let company: String
    public let summary: String
    public let status: String
    public init(id: String, title: String, company: String, summary: String, status: String) {
        self.id = id; self.title = title; self.company = company
        self.summary = summary; self.status = status
    }
}

public struct SubmissionViewModel: Equatable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let company: String
    public let status: String
    public let queuedAtDescription: String?
    public init(id: String, title: String, company: String, status: String, queuedAtDescription: String?) {
        self.id = id; self.title = title; self.company = company
        self.status = status; self.queuedAtDescription = queuedAtDescription
    }
}

public struct SettingsViewModel: Equatable, Sendable {
    public var serverURL: String
    public var hasToken: Bool
    public init(serverURL: String, hasToken: Bool) {
        self.serverURL = serverURL; self.hasToken = hasToken
    }
}

public struct AppViewModel: Equatable, Sendable {
    public var overview = OverviewViewModel()
    public var opportunitiesState: LoadState = .idle
    public var opportunities: [OpportunityViewModel] = []
    public var matchesState: LoadState = .idle
    public var matches: [MatchViewModel] = []
    public var proposalsState: LoadState = .idle
    public var proposals: [ProposalViewModel] = []
    public var submissionsState: LoadState = .idle
    public var submissions: [SubmissionViewModel] = []
    public var settings: SettingsViewModel
    public init(settings: SettingsViewModel) { self.settings = settings }
}
