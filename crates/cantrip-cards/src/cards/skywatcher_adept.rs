use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_flying};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{3}"), "Level up {3}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 2>, base_pt::<2, 2>, "LEVEL 1-2: 2/2"),
        static_ability(Layer::PtSet, level_up::this_in_band::<3, { i32::MAX }>, base_pt::<4, 2>, "LEVEL 3+: 4/2"),
        static_ability(Layer::Ability, level_up::this_in_band::<1, { i32::MAX }>, have_flying, "LEVEL 1+: Flying"),
    ],
    keywords: Keywords::NONE,
    ..oracle::SKYWATCHER_ADEPT
};
