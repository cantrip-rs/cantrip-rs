use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_indestructible, have_lifelink};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{1}"), "Level up {1}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<6, 11>, base_pt::<6, 6>, "LEVEL 6-11: 6/6"),
        static_ability(Layer::PtSet, level_up::this_in_band::<12, { i32::MAX }>, base_pt::<9, 9>, "LEVEL 12+: 9/9"),
        static_ability(Layer::Ability, level_up::this_in_band::<6, { i32::MAX }>, have_lifelink, "LEVEL 6+: Lifelink"),
        static_ability(Layer::Ability, level_up::this_in_band::<12, { i32::MAX }>, have_indestructible, "LEVEL 12+: Indestructible"),
    ],
    keywords: Keywords::NONE,
    ..oracle::TRANSCENDENT_MASTER
};
