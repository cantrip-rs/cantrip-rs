use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Exile target card from a graveyard." (CR 406.3, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD], effects::exile_first_target),
    ways: &[flashback::way(cost("{W}"), "Flashback {W}")],
    ..oracle::PURIFY_THE_GRAVE
};
