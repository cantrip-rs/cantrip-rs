use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_flying, have_vigilance};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{3}"), "Level up {3}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 3>, base_pt::<2, 3>, "LEVEL 1-3: 2/3"),
        static_ability(Layer::PtSet, level_up::this_in_band::<4, { i32::MAX }>, base_pt::<4, 4>, "LEVEL 4+: 4/4"),
        static_ability(Layer::Ability, level_up::this_in_band::<1, { i32::MAX }>, have_flying, "LEVEL 1+: Flying"),
        static_ability(Layer::Ability, level_up::this_in_band::<4, { i32::MAX }>, have_vigilance, "LEVEL 4+: Vigilance"),
    ],
    keywords: Keywords::NONE,
    ..oracle::KNIGHT_OF_CLIFFHAVEN
};
