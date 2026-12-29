use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, draw a card." (CR 603.2) and "{T}: This artifact deals 1 damage to any target."
/// (CR 115.4).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::draw_a_card, "At the beginning of your upkeep, draw a card."),
        ability(TAP, effects::damage_first_target::<1>, "{T}: This artifact deals 1 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::STAFF_OF_NIN
};
