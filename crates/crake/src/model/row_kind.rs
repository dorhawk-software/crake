//! Why a host is in a tunnel's list.

/// Why a host is in a tunnel's list, as craked writes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowKind {
    /// By hand, kept until forgotten.
    Added,
    Pinned,
    #[default]
    Learned,
    /// Sent direct with Undo.
    Direct,
    /// A short name chosen to be the tunnel's.
    Short,
}

impl From<&str> for RowKind {
    /// Another kind than these (a newer craked's): learned.
    fn from(text: &str) -> Self {
        use serde::de::IntoDeserializer;
        let text: serde::de::value::StrDeserializer<'_, serde::de::value::Error> =
            text.into_deserializer();
        serde::Deserialize::deserialize(text).unwrap_or_default()
    }
}

impl RowKind {
    /// Kept until forgotten: the Pinned tab's.
    pub fn is_kept(self) -> bool {
        matches!(self, Self::Added | Self::Pinned)
    }
}
