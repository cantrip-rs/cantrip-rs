use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_double_strike, have_first_strike};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{W}"), "Level up {W}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<2, 6>, base_pt::<3, 3>, "LEVEL 2-6: 3/3"),
        static_ability(Layer::PtSet, level_up::this_in_band::<7, { i32::MAX }>, base_pt::<4, 4>, "LEVEL 7+: 4/4"),
        static_ability(Layer::Ability, level_up::this_in_band::<2, 6>, have_first_strike, "LEVEL 2-6: First strike"),
        static_ability(Layer::Ability, level_up::this_in_band::<7, { i32::MAX }>, have_double_strike, "LEVEL 7+: Double strike"),
    ],
    keywords: Keywords::NONE,
    ..oracle::STUDENT_OF_WARFARE
};
