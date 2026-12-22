use cantrip_api::*;
use cantrip_mechanics::statics::base_pt;
use cantrip_mechanics::{level_up, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{3}"), "Level up {3}"),
        ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")
            .condition(level_up::band_condition::<4, { i32::MAX }>),
    ],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 3>, base_pt::<4, 2>, "LEVEL 1-3: 4/2"),
        static_ability(Layer::PtSet, level_up::this_in_band::<4, { i32::MAX }>, base_pt::<7, 3>, "LEVEL 4+: 7/3"),
    ],
    ..oracle::NULL_CHAMPION
};
