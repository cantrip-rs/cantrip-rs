use cantrip_api::*;
use cantrip_mechanics::{lands, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_if_you_sacrifice_a::<{ lands::sub(Subtype::Swamp) }>),
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        mana_ability(TAP.and(Cost::sacrifice(1, filters::land_type::<{ lands::sub(Subtype::Swamp) }>)), add_n(Mana::B, 4), "{T}, Sacrifice a Swamp: Add {B}{B}{B}{B}."),
    ],
    ..oracle::LAKE_OF_THE_DEAD
};
