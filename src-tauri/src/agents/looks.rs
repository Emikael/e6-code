//! Agent looks (BD-010, design §5.1 "Visor looks"): the eight characters, the eight head colours, and the rule that
//! picks a new agent's look from the looks the other agents have. Nothing is random and nothing comes from the name.

use serde::{Deserialize, Serialize};

/// A character: a head, an accessory and a resting face that always go together. Numbered 1 to 8, in look order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Character(u8);

impl Character {
    /// The characters in look order.
    pub const ALL: [Character; 8] = [
        Character(1),
        Character(2),
        Character(3),
        Character(4),
        Character(5),
        Character(6),
        Character(7),
        Character(8),
    ];

    fn index(self) -> usize {
        usize::from(self.0 - 1)
    }

    /// The row whose character pairs with this one when this one's head is taken in a colour.
    fn partner(self) -> Character {
        const PARTNERS: [u8; 8] = [6, 5, 4, 3, 2, 1, 8, 7];
        Character(PARTNERS[self.index()])
    }
}

impl TryFrom<u8> for Character {
    type Error = String;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        if (1..=8).contains(&number) {
            Ok(Character(number))
        } else {
            Err(format!("no character {number}"))
        }
    }
}

impl From<Character> for u8 {
    fn from(character: Character) -> u8 {
        character.0
    }
}

/// The eight head colours, the automatic hues of the art's colours, in look order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hue {
    #[serde(rename = "hue-250")]
    Hue250,
    #[serde(rename = "hue-325")]
    Hue325,
    #[serde(rename = "hue-50")]
    Hue50,
    #[serde(rename = "hue-130")]
    Hue130,
    #[serde(rename = "hue-175")]
    Hue175,
    #[serde(rename = "hue-85")]
    Hue85,
    #[serde(rename = "hue-215")]
    Hue215,
    #[serde(rename = "hue-15")]
    Hue15,
}

impl Hue {
    /// The colours in look order.
    pub const ALL: [Hue; 8] = [
        Hue::Hue250,
        Hue::Hue325,
        Hue::Hue50,
        Hue::Hue130,
        Hue::Hue175,
        Hue::Hue85,
        Hue::Hue215,
        Hue::Hue15,
    ];

    fn index(self) -> usize {
        self as usize
    }
}

/// An agent's look: a character in a colour. It is saved with the agent and never recomputed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Look {
    pub character: Character,
    pub colour: Hue,
}

impl Look {
    /// Look 1 to 8 of the table: that row's character in that row's colour.
    pub fn numbered(number: u8) -> Option<Look> {
        let character = Character::try_from(number).ok()?;
        Some(Look {
            character,
            colour: Hue::ALL[character.index()],
        })
    }

    /// The look a new agent gets beside agents with the looks `taken`.
    pub fn next(taken: &[Look]) -> Look {
        // The colour: the least used, first in order. While one is unused, that is the first unused one.
        let mut colour_uses = [0_usize; 8];
        let mut character_uses = [0_usize; 8];
        for look in taken {
            colour_uses[look.colour.index()] += 1;
            character_uses[look.character.index()] += 1;
        }
        let fewest = colour_uses.iter().min().copied().unwrap_or(0);
        let colour = Hue::ALL[colour_uses
            .iter()
            .position(|&uses| uses == fewest)
            .unwrap_or(0)];

        // Each character has its own head, so a head taken in this colour is that character taken in it.
        let free = |character: Character| !taken.contains(&Look { character, colour });
        let fewest_among = |candidates: &mut dyn Iterator<Item = Character>| {
            candidates.min_by_key(|character| character_uses[character.index()])
        };
        let own = Character::ALL[colour.index()];
        let character = if free(own) {
            own
        } else if free(own.partner()) {
            own.partner()
        } else {
            fewest_among(
                &mut Character::ALL
                    .into_iter()
                    .filter(|&character| free(character)),
            )
            .or_else(|| fewest_among(&mut Character::ALL.into_iter()))
            .unwrap_or(own)
        };
        Look { character, colour }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(number: u8) -> Look {
        Look::numbered(number).unwrap()
    }

    fn pair(character: u8, colour: Hue) -> Look {
        Look {
            character: Character::try_from(character).unwrap(),
            colour,
        }
    }

    fn team() -> Vec<Look> {
        (1..=5).map(look).collect()
    }

    /// Adds `count` agents, each with the look the rule picks.
    fn add(looks: &mut Vec<Look>, count: usize) {
        for _ in 0..count {
            let next = Look::next(looks);
            looks.push(next);
        }
    }

    #[test]
    fn the_first_agent_after_the_team_gets_look_6() {
        assert_eq!(Look::next(&team()), look(6));
    }

    #[test]
    fn removing_reviewer_from_the_team_frees_look_2() {
        let looks = [look(1), look(3), look(4), look(5)];
        assert_eq!(Look::next(&looks), look(2));
    }

    #[test]
    fn removing_builder_from_the_team_frees_look_1() {
        let looks = [look(2), look(3), look(4), look(5)];
        assert_eq!(Look::next(&looks), look(1));
    }

    #[test]
    fn the_second_agent_after_one_agent_gets_look_2() {
        assert_eq!(Look::next(&[look(1)]), look(2));
    }

    #[test]
    fn agents_9_to_16_get_the_pairs_of_design_5_1() {
        let mut looks = team();
        add(&mut looks, 11);
        assert_eq!(
            &looks[8..16],
            &[
                pair(6, Hue::Hue250),
                pair(5, Hue::Hue325),
                pair(4, Hue::Hue50),
                pair(3, Hue::Hue130),
                pair(2, Hue::Hue175),
                pair(1, Hue::Hue85),
                pair(8, Hue::Hue215),
                pair(7, Hue::Hue15),
            ]
        );
    }

    #[test]
    fn removing_three_of_16_frees_look_1_first() {
        let mut looks = team();
        add(&mut looks, 11);
        looks.retain(|&each| {
            each != pair(1, Hue::Hue250)
                && each != pair(4, Hue::Hue130)
                && each != pair(4, Hue::Hue50)
        });
        assert_eq!(looks.len(), 13);
        assert_eq!(Look::next(&looks), look(1));
    }

    #[test]
    fn sixty_four_agents_have_sixty_four_different_pairs() {
        let mut looks = team();
        add(&mut looks, 59);
        let different: std::collections::HashSet<_> = looks.iter().collect();
        assert_eq!(different.len(), 64);
    }

    #[test]
    fn the_65th_agent_shares_a_pair_with_an_earlier_one() {
        let mut looks = Vec::new();
        add(&mut looks, 65);
        let different: std::collections::HashSet<_> = looks.iter().collect();
        assert_eq!(different.len(), 64);
    }

    #[test]
    fn a_look_is_saved_as_its_character_number_and_colour_name() {
        let saved = serde_json::to_value(pair(6, Hue::Hue250)).unwrap();
        assert_eq!(
            saved,
            serde_json::json!({ "character": 6, "colour": "hue-250" })
        );
        let read: Look = serde_json::from_value(saved).unwrap();
        assert_eq!(read, pair(6, Hue::Hue250));
        assert!(
            serde_json::from_value::<Look>(
                serde_json::json!({ "character": 9, "colour": "hue-250" })
            )
            .is_err()
        );
    }
}
