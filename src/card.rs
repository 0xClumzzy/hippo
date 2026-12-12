//! The card schema - the unit of learning.

use serde::Deserialize;

use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Domain {
    Cyber,
    Research,
    #[serde(rename = "self")]
    SelfImprovement,
    Quant,
    Lowlevel,
    Langs,
    Ai,
    Philosophy,
    Psychology,
    Misc,
}

pub const DOMAINS: [Domain; 10] = [
    Domain::Cyber,
    Domain::Research,
    Domain::SelfImprovement,
    Domain::Quant,
    Domain::Lowlevel,
    Domain::Langs,
    Domain::Ai,
    Domain::Philosophy,
    Domain::Psychology,
    Domain::Misc,
];

impl Domain {
    pub fn key(self) -> &'static str {
        match self {
            Domain::Cyber => "cyber",
            Domain::Research => "research",
            Domain::SelfImprovement => "self",
            Domain::Quant => "quant",
            Domain::Lowlevel => "lowlevel",
            Domain::Langs => "langs",
            Domain::Ai => "ai",
            Domain::Philosophy => "philosophy",
            Domain::Psychology => "psychology",
            Domain::Misc => "misc",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        DOMAINS.into_iter().find(|domain| domain.key() == key)
    }

    pub fn color(self) -> (u8, u8, u8) {
        match self {
            Domain::Cyber => ui::PINK,
            Domain::Research => (245, 239, 230),
            Domain::SelfImprovement => (255, 201, 222),
            Domain::Quant => ui::MINT,
            Domain::Lowlevel => (165, 216, 255),
            Domain::Langs => (255, 216, 168),
            Domain::Ai => ui::LAVENDER,
            Domain::Philosophy => ui::BUTTER,
            Domain::Psychology => (229, 199, 255),
            Domain::Misc => (178, 235, 218),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceKind {
    Read,
    Watch,
    Code,
    Paper,
    Tool,
}

impl ResourceKind {
    pub fn label(self) -> &'static str {
        match self {
            ResourceKind::Read => "read",
            ResourceKind::Watch => "watch",
            ResourceKind::Code => "code",
            ResourceKind::Paper => "paper",
            ResourceKind::Tool => "tool",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Resource {
    pub kind: ResourceKind,
    pub title: String,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub domain: Domain,
    pub difficulty: u8,
    pub hours: u8,
    pub hook: String,
    #[serde(default)]
    pub prereqs: Vec<String>,
    #[serde(default)]
    pub objectives: Vec<String>,
    #[serde(default)]
    pub resources: Vec<Resource>,
    pub challenge: String,
    #[serde(default)]
    pub checkpoints: Vec<String>,
    #[serde(default)]
    pub mastery: Vec<String>,
    /// An 8-hour capstone that combines `domain` with `second_domain`.
    #[serde(default)]
    pub boss: bool,
    #[serde(default)]
    pub second_domain: Option<Domain>,
}

impl Card {
    pub fn rarity(&self) -> Rarity {
        Rarity::of(self)
    }

    pub fn validate(&self) -> Vec<String> {
        let mut issues = Vec::new();
        if !self.id.starts_with(&format!("{}-", self.domain.key())) {
            issues.push(format!("id `{}` should start with `{}-`", self.id, self.domain.key()));
        }
        if !(1..=5).contains(&self.difficulty) {
            issues.push("difficulty should be 1-5".to_string());
        }
        if !(4..=8).contains(&self.hours) {
            issues.push("hours should be 4-8".to_string());
        }
        if self.boss {
            if self.hours != 8 {
                issues.push("boss cards should be 8-hour capstones".to_string());
            }
            match self.second_domain {
                None => issues.push("boss cards need a second domain".to_string()),
                Some(second_domain) if second_domain == self.domain => {
                    issues.push("boss cards need two different domains".to_string());
                }
                Some(_) => {}
            }
        } else if self.second_domain.is_some() {
            issues.push("second_domain is only for boss cards".to_string());
        }
        if self.title.trim().is_empty() {
            issues.push("the title is empty".to_string());
        }
        if self.hook.trim().is_empty() {
            issues.push("the hook is empty".to_string());
        }
        if self.objectives.is_empty() {
            issues.push("add at least one objective".to_string());
        }
        if self.resources.is_empty() {
            issues.push("add at least one resource".to_string());
        }
        if self.challenge.trim().is_empty() {
            issues.push("the challenge is empty".to_string());
        }
        if self.checkpoints.is_empty() {
            issues.push("add at least one checkpoint".to_string());
        }
        if self.mastery.is_empty() {
            issues.push("add at least one mastery criterion".to_string());
        }
        issues
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub fn of(card: &Card) -> Self {
        let score = card.difficulty as u16 * 2 + card.hours.saturating_sub(4) as u16;
        match score {
            12.. => Rarity::Legendary,
            9..=11 => Rarity::Epic,
            6..=8 => Rarity::Rare,
            _ => Rarity::Common,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Rarity::Common => "common",
            Rarity::Rare => "rare",
            Rarity::Epic => "epic",
            Rarity::Legendary => "legendary",
        }
    }

    pub fn multiplier(self) -> f64 {
        match self {
            Rarity::Common => 1.0,
            Rarity::Rare => 1.25,
            Rarity::Epic => 1.5,
            Rarity::Legendary => 2.0,
        }
    }

    pub fn color(self) -> (u8, u8, u8) {
        match self {
            Rarity::Common => (200, 200, 210),
            Rarity::Rare => ui::MINT,
            Rarity::Epic => ui::LAVENDER,
            Rarity::Legendary => ui::PINK,
        }
    }

    pub fn weight(self) -> f64 {
        match self {
            Rarity::Common => 1.0,
            Rarity::Rare => 0.8,
            Rarity::Epic => 0.5,
            Rarity::Legendary => 0.3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
id = "ai-agent-loop"
title = "Build an agent loop from scratch"
domain = "ai"
difficulty = 3
hours = 6
hook = "An agent is a while loop with tools."

objectives = ["Explain the loop"]
resources = [{ kind = "paper", title = "ReAct" }]
challenge = "Build it."
checkpoints = ["Why a fixed point?"]
mastery = ["Passes 5 tasks"]
"#;

    #[test]
    fn parses_a_card() {
        let card: Card = toml::from_str(SAMPLE).unwrap();
        assert_eq!(card.id, "ai-agent-loop");
        assert_eq!(card.domain, Domain::Ai);
        assert_eq!(card.resources[0].kind.label(), "paper");
        assert!(card.validate().is_empty());
    }

    #[test]
    fn rarity_from_grind() {
        let mut card: Card = toml::from_str(SAMPLE).unwrap();
        assert_eq!(Rarity::of(&card), Rarity::Rare);
        card.difficulty = 5;
        card.hours = 8;
        assert_eq!(Rarity::of(&card), Rarity::Legendary);
        card.difficulty = 1;
        card.hours = 4;
        assert_eq!(Rarity::of(&card), Rarity::Common);
    }

    #[test]
    fn boss_cards_are_8h_capstones_across_two_domains() {
        let mut card: Card = toml::from_str(SAMPLE).unwrap();
        card.boss = true;
        card.hours = 8;
        card.second_domain = Some(Domain::Cyber);
        assert!(card.validate().is_empty());

        card.hours = 6;
        card.second_domain = Some(Domain::Ai);
        let issues = card.validate();
        assert!(issues.iter().any(|issue| issue.contains("8-hour")));
        assert!(issues.iter().any(|issue| issue.contains("two different domains")));
    }

    #[test]
    fn validation_catches_bad_ranges() {
        let mut card: Card = toml::from_str(SAMPLE).unwrap();
        card.hours = 2;
        card.id = "nope".to_string();
        let issues = card.validate();
        assert!(issues.iter().any(|issue| issue.contains("hours")));
        assert!(issues.iter().any(|issue| issue.contains("should start with")));
    }
}
