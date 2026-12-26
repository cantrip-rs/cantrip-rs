use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand." (CR 400.3, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand),
    ways: &[flashback::way(cost("{4}{U}"), "Flashback {4}{U}")],
    ..oracle::SILENT_DEPARTURE
};
