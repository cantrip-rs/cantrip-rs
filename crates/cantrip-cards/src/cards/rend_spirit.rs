use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Destroy target Spirit." (CR 701.8a, 608.2b): the creature type alone, with no "creature", "card" or "spell" beside it, means any
/// permanent of that type (CR 109.2), so a Spirit that is not a creature is a legal target too.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Spirit) }>)], effects::destroy_first_target),
    ..oracle::REND_SPIRIT
};
