use cantrip_api::*;
use cantrip_mechanics::{effects, foretell};
use cantrip_oracle as oracle;

/// "Scry 2, then draw two cards." (CR 701.22a, 121.1). Foretell {1}{U} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::scry_then_draw_two::<2>),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{U}")),
    ..oracle::BEHOLD_THE_MULTIVERSE
};
