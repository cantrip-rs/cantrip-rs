use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "{2}{R}: Target creature attacks this turn if able." (CR 508.1d, 611.2c): a requirement on the one creature the ability
/// targeted, for the rest of the turn; the creature's controller still chooses what it attacks (the Goblin Diplomats ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}"),
        combat::target_creature_attacks_this_turn_if_able,
        "{2}{R}: Target creature attacks this turn if able.",
    )
    .targets(&[targets::CREATURE])],
    lasting_rules: &[LastingRule { text: "Target creature attacks this turn if able.", ..combat::MUST_ATTACK_THIS_TURN }],
    ..oracle::HECKLING_FIENDS
};
