use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, targets};
use cantrip_oracle as oracle;

/// "Counter target spell." (CR 701.6a). Foretell {1}{U} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{U}")),
    ..oracle::SAW_IT_COMING
};
