//! API types for the Radar server. Unknown fields are ignored, so
//! server additions do not break older clients (offline-friendly).
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Health {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub db: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Overview {
    #[serde(default)]
    pub opportunities: Option<u64>,
    #[serde(default)]
    pub matches: Option<u64>,
    #[serde(default)]
    pub proposals: Option<u64>,
    #[serde(default)]
    pub submissions: Option<u64>,
}

macro_rules! row {
    ($name:ident) => {
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
        pub struct $name {
            #[serde(default)]
            pub id: String,
            #[serde(default)]
            pub title: String,
            #[serde(default)]
            pub company: String,
            #[serde(default)]
            pub status: String,
            #[serde(default)]
            pub score: Option<f64>,
            #[serde(default)]
            pub updated_at: String,
        }
    };
}
row!(Opportunity);
row!(Match);
row!(Proposal);
row!(Submission);

/// List endpoints return either a bare array or an object wrapping one;
/// `parse_list` accepts both plus `{items|results|data: [...]}`.
pub fn parse_list<T: for<'de> Deserialize<'de>>(body: &str) -> Result<Vec<T>, String> {
    if let Ok(v) = serde_json::from_str::<Vec<T>>(body) {
        return Ok(v);
    }
    let v: Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    for key in [
        "items",
        "results",
        "data",
        "opportunities",
        "matches",
        "proposals",
        "submissions",
    ] {
        if let Some(arr) = v.get(key) {
            return serde_json::from_value(arr.clone()).map_err(|e| e.to_string());
        }
    }
    Err("no list field in response".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_shapes() {
        assert_eq!(
            parse_list::<Opportunity>(r#"[{"id":"1","title":"x","new":1}]"#)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            parse_list::<Match>(r#"{"items":[{"id":"2"}]}"#).unwrap()[0].id,
            "2"
        );
    }
}
