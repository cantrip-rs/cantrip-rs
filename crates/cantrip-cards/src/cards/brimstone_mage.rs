use cantrip_api::*;
use cantrip_mechanics::statics::base_pt;
use cantrip_mechanics::{effects, level_up, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{3}{R}"), "Level up {3}{R}"),
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.")
            .targets(&[targets::ANY])
            .condition(level_up::band_condition::<1, 2>),
        ability(TAP, effects::damage_first_target::<3>, "{T}: This creature deals 3 damage to any target.")
            .targets(&[targets::ANY])
            .condition(level_up::band_condition::<3, { i32::MAX }>),
    ],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 2>, base_pt::<2, 3>, "LEVEL 1-2: 2/3"),
        static_ability(Layer::PtSet, level_up::this_in_band::<3, { i32::MAX }>, base_pt::<2, 4>, "LEVEL 3+: 2/4"),
    ],
    ..oracle::BRIMSTONE_MAGE
};
