use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    ways: &[flashback::way(cost("{2}{R}"), "Flashback {2}{R}")],
    ..oracle::MYSTIC_RETRIEVAL
};
