use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent to its owner's hand." (CR 400.3). Foretell {U} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::return_first_target_to_hand),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{U}")),
    ..oracle::DEPART_THE_REALM
};
