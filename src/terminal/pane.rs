use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitDirection {
    Vertical,
    Horizontal,
    None,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pane {
    pub id: Uuid,
    pub split: SplitDirection,
    pub ratio: f32,
    #[serde(skip)]
    pub is_crashed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pane_can_be_serialized_and_deserialized() {
        let pane = Pane {
            id: Uuid::new_v4(),
            split: SplitDirection::Vertical,
            ratio: 0.5,
            is_crashed: false,
        };

        let serialized = toml::to_string(&pane).expect("Failed to serialize Pane");
        let deserialized: Pane = toml::from_str(&serialized).expect("Failed to deserialize Pane");

        assert_eq!(pane, deserialized);
    }
}
