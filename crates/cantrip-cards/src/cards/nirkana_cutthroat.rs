use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_deathtouch, have_first_strike};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{2}{B}"), "Level up {2}{B}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 2>, base_pt::<4, 3>, "LEVEL 1-2: 4/3"),
        static_ability(Layer::PtSet, level_up::this_in_band::<3, { i32::MAX }>, base_pt::<5, 4>, "LEVEL 3+: 5/4"),
        static_ability(Layer::Ability, level_up::this_in_band::<1, { i32::MAX }>, have_deathtouch, "LEVEL 1+: Deathtouch"),
        static_ability(Layer::Ability, level_up::this_in_band::<3, { i32::MAX }>, have_first_strike, "LEVEL 3+: First strike"),
    ],
    keywords: Keywords::NONE,
    ..oracle::NIRKANA_CUTTHROAT
};
