use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    ways: &[flashback::way(cost("{4}{B}"), "Flashback {4}{B}")],
    ..oracle::MORGUE_THEFT
};
