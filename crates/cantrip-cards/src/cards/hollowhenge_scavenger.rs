use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Morbid — When this creature enters, if a creature died this turn, you gain 5 life." (CR 603.4, 700.4): any creature's
/// death this turn, tokens included, asked as the ability would trigger and again as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::gain_life_amount::<5>,
        "Morbid — When this creature enters, if a creature died this turn, you gain 5 life.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::HOLLOWHENGE_SCAVENGER
};
