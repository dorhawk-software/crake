//! What the log's line draws beside its sentences: a routed host's race,
//! and a tunnel lost and back (design/DESIGN.md, "The identity pass").

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Why a host was routed: the direct attempt, and how soon a tunnel answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Race {
    pub direct: Direct,
    #[serde(rename = "through_ms", with = "millis")]
    pub through: Duration,
}

/// How the direct attempt ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direct {
    /// No answer, after waiting so long.
    NoAnswer {
        #[serde(rename = "ms", with = "millis")]
        waited: Duration,
    },
    Refused,
    /// A router said it can't reach the host.
    Unreachable,
}

/// A tunnel's gateway lost, or back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outage {
    Lost,
    Back {
        #[serde(rename = "gone_secs", with = "secs")]
        gone: Duration,
    },
}

/// A duration as the log's file keeps it, in whole milliseconds.
mod millis {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(kept: &Duration, to: S) -> Result<S::Ok, S::Error> {
        kept.as_millis().serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Duration, D::Error> {
        u64::deserialize(from).map(Duration::from_millis)
    }
}

/// The same in whole seconds.
mod secs {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(kept: &Duration, to: S) -> Result<S::Ok, S::Error> {
        kept.as_secs().serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Duration, D::Error> {
        u64::deserialize(from).map(Duration::from_secs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They're kept in the log's file: these words stay readable.
    #[test]
    fn they_read_back_as_they_were_written() {
        let race = Race {
            direct: Direct::NoAnswer {
                waited: Duration::from_secs(3),
            },
            through: Duration::from_millis(38),
        };
        let text = r#"{"direct":{"no_answer":{"ms":3000}},"through_ms":38}"#;
        assert_eq!(serde_json::to_string(&race).unwrap(), text);
        assert_eq!(serde_json::from_str::<Race>(text).unwrap(), race);
        for (outage, text) in [
            (Outage::Lost, r#""lost""#),
            (
                Outage::Back {
                    gone: Duration::from_secs(42),
                },
                r#"{"back":{"gone_secs":42}}"#,
            ),
        ] {
            assert_eq!(serde_json::to_string(&outage).unwrap(), text);
            assert_eq!(serde_json::from_str::<Outage>(text).unwrap(), outage);
        }
    }
}
