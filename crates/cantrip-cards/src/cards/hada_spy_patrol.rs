use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_cant_be_blocked, have_shroud};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{2}{U}"), "Level up {2}{U}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 2>, base_pt::<2, 2>, "LEVEL 1-2: 2/2"),
        static_ability(Layer::PtSet, level_up::this_in_band::<3, { i32::MAX }>, base_pt::<3, 3>, "LEVEL 3+: 3/3"),
        static_ability(Layer::Ability, level_up::this_in_band::<1, { i32::MAX }>, have_cant_be_blocked, "LEVEL 1+: Can't be blocked"),
        static_ability(Layer::Ability, level_up::this_in_band::<3, { i32::MAX }>, have_shroud, "LEVEL 3+: Shroud"),
    ],
    keywords: Keywords::NONE,
    ..oracle::HADA_SPY_PATROL
};
