use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_battlefield),
    ways: &[flashback::way(cost("{3}{W}"), "Flashback {3}{W}")],
    ..oracle::UNBURIAL_RITES
};
