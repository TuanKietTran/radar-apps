//! Crux app: all Radar client business logic. Shells render ViewModel,
//! send Event, and perform Effect (render + HTTP to the Radar server only).
use crux_core::{
    macros::effect,
    render::{self, RenderOperation},
    App, Command,
};
use crux_http::{command::Http, HttpRequest};
use radar_types::{parse_list, Match, Opportunity, Overview, Proposal, Submission};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Screen {
    #[default]
    Overview,
    Opportunities,
    Matches,
    Proposals,
    Submissions,
    Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub server_url: String,
    pub has_token: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            server_url: "http://127.0.0.1:8000".into(),
            has_token: false,
        }
    }
}

#[derive(Debug, Default)]
pub struct Model {
    pub screen: Screen,
    pub settings: Settings,
    pub loading: bool,
    pub error: Option<String>,
    pub overview: Option<Overview>,
    pub opportunities: Vec<Opportunity>,
    pub matches: Vec<Match>,
    pub proposals: Vec<Proposal>,
    pub submissions: Vec<Submission>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    Navigate(Screen),
    Refresh,
    SetServerUrl(String),
    SetHasToken(bool),
    #[serde(skip)]
    OverviewLoaded(Result<String, String>),
    #[serde(skip)]
    OpportunitiesLoaded(Result<String, String>),
    #[serde(skip)]
    MatchesLoaded(Result<String, String>),
    #[serde(skip)]
    ProposalsLoaded(Result<String, String>),
    #[serde(skip)]
    SubmissionsLoaded(Result<String, String>),
}

#[effect(typegen)]
pub enum Effect {
    Render(RenderOperation),
    Http(HttpRequest),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ViewModel {
    pub screen: Screen,
    pub loading: bool,
    pub error: Option<String>,
    pub server_url: String,
    pub has_token: bool,
    pub overview: Option<Overview>,
    pub opportunities: Vec<Opportunity>,
    pub matches: Vec<Match>,
    pub proposals: Vec<Proposal>,
    pub submissions: Vec<Submission>,
}

#[derive(Default)]
pub struct RadarApp;

fn get(model: &Model, path: &str) -> crux_http::command::RequestBuilder<Effect, Event> {
    let url = format!(
        "{}{}",
        model.settings.server_url.trim_end_matches('/'),
        path
    );
    Http::get(url)
}

impl App for RadarApp {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Model) -> Command<Effect, Event> {
        match event {
            Event::Navigate(s) => {
                model.screen = s;
                return self.update(Event::Refresh, model);
            }
            Event::SetServerUrl(u) => model.settings.server_url = u,
            Event::SetHasToken(v) => model.settings.has_token = v,
            Event::Refresh => {
                model.loading = true;
                model.error = None;
                let cmd = match model.screen {
                    Screen::Overview => get(model, "/api/overview").build().then_send(|r| {
                        Event::OverviewLoaded(
                            r.map(|x| {
                                String::from_utf8_lossy(
                                    x.body().map(Vec::as_slice).unwrap_or_default(),
                                )
                                .into_owned()
                            })
                            .map_err(|e| e.to_string()),
                        )
                    }),
                    Screen::Opportunities => {
                        get(model, "/api/opportunities").build().then_send(|r| {
                            Event::OpportunitiesLoaded(
                                r.map(|x| {
                                    String::from_utf8_lossy(
                                        x.body().map(Vec::as_slice).unwrap_or_default(),
                                    )
                                    .into_owned()
                                })
                                .map_err(|e| e.to_string()),
                            )
                        })
                    }
                    Screen::Matches => get(model, "/api/matches").build().then_send(|r| {
                        Event::MatchesLoaded(
                            r.map(|x| {
                                String::from_utf8_lossy(
                                    x.body().map(Vec::as_slice).unwrap_or_default(),
                                )
                                .into_owned()
                            })
                            .map_err(|e| e.to_string()),
                        )
                    }),
                    Screen::Proposals => get(model, "/api/proposals").build().then_send(|r| {
                        Event::ProposalsLoaded(
                            r.map(|x| {
                                String::from_utf8_lossy(
                                    x.body().map(Vec::as_slice).unwrap_or_default(),
                                )
                                .into_owned()
                            })
                            .map_err(|e| e.to_string()),
                        )
                    }),
                    Screen::Submissions => get(model, "/api/submissions").build().then_send(|r| {
                        Event::SubmissionsLoaded(
                            r.map(|x| {
                                String::from_utf8_lossy(
                                    x.body().map(Vec::as_slice).unwrap_or_default(),
                                )
                                .into_owned()
                            })
                            .map_err(|e| e.to_string()),
                        )
                    }),
                    Screen::Settings => {
                        model.loading = false;
                        return render::render();
                    }
                };
                return Command::all([render::render(), cmd]);
            }
            Event::OverviewLoaded(r) => {
                model.loading = false;
                match r.and_then(|b| serde_json::from_str(&b).map_err(|e| e.to_string())) {
                    Ok(v) => model.overview = Some(v),
                    Err(e) => model.error = Some(e),
                }
            }
            Event::OpportunitiesLoaded(r) => {
                model.loading = false;
                match r.and_then(|b| parse_list(&b)) {
                    Ok(v) => model.opportunities = v,
                    Err(e) => model.error = Some(e),
                }
            }
            Event::MatchesLoaded(r) => {
                model.loading = false;
                match r.and_then(|b| parse_list(&b)) {
                    Ok(v) => model.matches = v,
                    Err(e) => model.error = Some(e),
                }
            }
            Event::ProposalsLoaded(r) => {
                model.loading = false;
                match r.and_then(|b| parse_list(&b)) {
                    Ok(v) => model.proposals = v,
                    Err(e) => model.error = Some(e),
                }
            }
            Event::SubmissionsLoaded(r) => {
                model.loading = false;
                match r.and_then(|b| parse_list(&b)) {
                    Ok(v) => model.submissions = v,
                    Err(e) => model.error = Some(e),
                }
            }
        }
        render::render()
    }

    fn view(&self, model: &Model) -> ViewModel {
        ViewModel {
            screen: model.screen,
            loading: model.loading,
            error: model.error.clone(),
            server_url: model.settings.server_url.clone(),
            has_token: model.settings.has_token,
            overview: model.overview.clone(),
            opportunities: model.opportunities.clone(),
            matches: model.matches.clone(),
            proposals: model.proposals.clone(),
            submissions: model.submissions.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigate_and_mock_transport() {
        // Mock transport: feed a canned body as the HTTP effect result.
        let app = RadarApp;
        let mut m = Model::default();
        let _ = app.update(Event::Navigate(Screen::Opportunities), &mut m);
        assert!(m.loading);
        let _ = app.update(
            Event::OpportunitiesLoaded(Ok(r#"[{"id":"1","title":"Dev"}]"#.into())),
            &mut m,
        );
        assert!(!m.loading);
        assert_eq!(app.view(&m).opportunities[0].title, "Dev");
        let _ = app.update(Event::MatchesLoaded(Err("offline".into())), &mut m);
        assert_eq!(m.error.as_deref(), Some("offline")); // cached data kept
        assert_eq!(m.opportunities.len(), 1);
    }

    #[test]
    fn settings_refresh_never_loads() {
        let app = RadarApp;
        let mut m = Model::default();
        let _ = app.update(Event::Navigate(Screen::Settings), &mut m);
        assert_eq!(m.screen, Screen::Settings);
        assert!(!m.loading);
        let _ = app.update(Event::Refresh, &mut m);
        assert!(!m.loading);
    }

    #[test]
    fn settings_events_reach_view() {
        let app = RadarApp;
        let mut m = Model::default();
        let _ = app.update(Event::SetServerUrl("http://host:9000/".into()), &mut m);
        let _ = app.update(Event::SetHasToken(true), &mut m);
        let v = app.view(&m);
        assert_eq!(v.server_url, "http://host:9000/");
        assert!(v.has_token);
    }

    #[test]
    fn overview_error_keeps_cache() {
        let app = RadarApp;
        let mut m = Model::default();
        let _ = app.update(Event::OverviewLoaded(Ok("{}".into())), &mut m);
        assert!(m.overview.is_some());
        assert!(!m.loading);
        let _ = app.update(Event::OverviewLoaded(Err("down".into())), &mut m);
        assert_eq!(m.error.as_deref(), Some("down"));
        assert!(m.overview.is_some());
    }

    #[test]
    fn parse_error_sets_error_and_clears_loading() {
        let app = RadarApp;
        let mut m = Model {
            loading: true,
            ..Model::default()
        };
        let _ = app.update(Event::ProposalsLoaded(Ok("nope".into())), &mut m);
        assert!(!m.loading);
        assert!(m.error.is_some());
        assert!(m.proposals.is_empty());
    }

    #[test]
    fn refresh_clears_error_and_loads() {
        let app = RadarApp;
        let mut m = Model::default();
        let _ = app.update(Event::MatchesLoaded(Err("offline".into())), &mut m);
        assert!(m.error.is_some());
        let _ = app.update(Event::Navigate(Screen::Matches), &mut m);
        assert!(m.loading);
        assert!(m.error.is_none());
    }
}
