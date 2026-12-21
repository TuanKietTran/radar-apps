//! View models and the adapter seam to radar-core.
//!
//! Until radar-core lands, pages render from a [`RadarSource`]. The core
//! adapter will map radar-core view models into these structs; the mock
//! below keeps web/desktop runnable and testable offline. No network
//! runs in a view handler and no count is invented: `None` means not
//! fetched and renders as unknown, never as 0.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Overview,
    Opportunities,
    Matches,
    Proposals,
    Submissions,
    Settings,
}

impl Screen {
    pub const ALL: [Screen; 6] = [
        Screen::Overview,
        Screen::Opportunities,
        Screen::Matches,
        Screen::Proposals,
        Screen::Submissions,
        Screen::Settings,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Screen::Overview => "Overview",
            Screen::Opportunities => "Opportunities",
            Screen::Matches => "Matches",
            Screen::Proposals => "Proposals",
            Screen::Submissions => "Submissions",
            Screen::Settings => "Settings",
        }
    }
    pub fn subtitle(self) -> &'static str {
        match self {
            Screen::Overview => "Pipeline and what needs you",
            Screen::Opportunities => "Triage incoming roles",
            Screen::Matches => "Fit against your profile",
            Screen::Proposals => "Drafts awaiting approval",
            Screen::Submissions => "Outbox and send gate",
            Screen::Settings => "Server and session",
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub meta: String,
    pub status: String,
    pub score: Option<u8>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Snapshot {
    pub connected: bool,
    pub base_url: Option<String>,
    pub error: Option<String>,
    pub opportunities: Option<u32>,
    pub matches: Option<u32>,
    pub proposals: Option<u32>,
    pub queued: Option<u32>,
    pub rows: Vec<Row>,
}

/// Adapter seam: radar-core (later) and the mock (now) both produce a
/// snapshot per screen. Implementations must not enable real submissions;
/// queueing and approval go through the Radar server send gate only.
pub trait RadarSource {
    fn snapshot(&self, screen: Screen) -> Snapshot;
}

pub struct MockSource {
    pub base_url: String,
}

impl Default for MockSource {
    fn default() -> Self {
        Self {
            base_url: "http://127.0.0.1:8000".to_string(),
        }
    }
}

fn row(id: &str, title: &str, meta: &str, status: &str, score: Option<u8>) -> Row {
    Row {
        id: id.to_string(),
        title: title.to_string(),
        meta: meta.to_string(),
        status: status.to_string(),
        score,
    }
}

impl RadarSource for MockSource {
    fn snapshot(&self, screen: Screen) -> Snapshot {
        let rows = match screen {
            Screen::Overview | Screen::Opportunities => vec![
                row(
                    "opp-1",
                    "Senior .NET engineer",
                    "Example Co - Ho Chi Minh City",
                    "new",
                    Some(82),
                ),
                row(
                    "opp-2",
                    "Fullstack developer",
                    "Sample Labs - hybrid",
                    "triaged",
                    Some(64),
                ),
            ],
            Screen::Matches => vec![row(
                "m-1",
                "Senior .NET engineer",
                "dotnet, postgres, llm tooling",
                "strong fit",
                Some(82),
            )],
            Screen::Proposals => vec![row(
                "p-1",
                "Proposal for Example Co",
                "draft, not sent",
                "awaiting approval",
                None,
            )],
            Screen::Submissions => vec![row(
                "s-1",
                "Example Co application",
                "held by send gate",
                "queued",
                None,
            )],
            Screen::Settings => Vec::new(),
        };
        Snapshot {
            connected: false,
            base_url: Some(self.base_url.clone()),
            error: None,
            opportunities: Some(2),
            matches: Some(1),
            proposals: Some(1),
            queued: Some(1),
            rows,
        }
    }
}

/// Amber is reserved for scores at 70 and above; below stays grey.
pub fn score_class(score: Option<u8>) -> &'static str {
    match score {
        Some(s) if s >= 70 => "score score-high",
        Some(_) => "score",
        None => "score score-none",
    }
}

pub fn count_label(count: Option<u32>) -> String {
    count
        .map(|c| c.to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn amber_only_at_70_plus() {
        assert_eq!(score_class(Some(70)), "score score-high");
        assert_eq!(score_class(Some(69)), "score");
        assert_eq!(score_class(None), "score score-none");
    }
    #[test]
    fn missing_count_is_unknown_not_zero() {
        assert_eq!(count_label(None), "unknown");
        assert_eq!(count_label(Some(0)), "0");
    }
    #[test]
    fn mock_never_claims_connected() {
        let snap = MockSource::default().snapshot(Screen::Overview);
        assert!(!snap.connected);
        assert_eq!(snap.rows.len(), 2);
    }
}
