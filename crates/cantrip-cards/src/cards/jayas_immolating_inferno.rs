use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The legendary sorcery restriction (CR 205.4e) is the game's own, from the type line.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, 3)], effects::x_damage_to_each_target),
    ..oracle::JAYAS_IMMOLATING_INFERNO
};
