use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_first_strike};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{2}"), "Level up {2}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 4>, base_pt::<2, 2>, "LEVEL 1-4: 2/2"),
        static_ability(Layer::PtSet, level_up::this_in_band::<5, { i32::MAX }>, base_pt::<5, 5>, "LEVEL 5+: 5/5"),
        static_ability(Layer::Ability, level_up::this_in_band::<5, { i32::MAX }>, have_first_strike, "LEVEL 5+: First strike"),
    ],
    keywords: Keywords::NONE,
    ..oracle::CARAVAN_ESCORT
};
