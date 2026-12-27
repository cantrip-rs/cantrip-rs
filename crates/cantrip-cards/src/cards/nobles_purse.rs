use cantrip_api::*;
use cantrip_mechanics::{mana, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This artifact enters tapped and with three coin counters on it." (CR 614.1c, 122.6): the same enters-with-counters form as Vivid Crag.
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::Coin as usize }, 3>),
    // "{T}, Remove a coin counter from this artifact: Create a Treasure token." The Treasure is a token, not a mana ability (CR 605.1a):
    // it makes mana only later, when it is sacrificed.
    abilities: &[ability(
        cost("{T}").and(remove_counters(CounterKind::Coin, 1)),
        tokens::create_a_treasure,
        "{T}, Remove a coin counter from this artifact: Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )],
    ..oracle::NOBLES_PURSE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
