use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_trample};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{2}{G}"), "Level up {2}{G}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 3>, base_pt::<4, 4>, "LEVEL 1-3: 4/4"),
        static_ability(Layer::PtSet, level_up::this_in_band::<4, { i32::MAX }>, base_pt::<6, 6>, "LEVEL 4+: 6/6"),
        static_ability(Layer::Ability, level_up::this_in_band::<4, { i32::MAX }>, have_trample, "LEVEL 4+: Trample"),
    ],
    keywords: Keywords::NONE,
    ..oracle::BEASTBREAKER_OF_BALA_GED
};
