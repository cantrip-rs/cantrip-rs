use cantrip_api::*;
use cantrip_mechanics::statics::base_pt;
use cantrip_mechanics::{effects, level_up, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{1}{B}"), "Level up {1}{B}"),
        ability(cost("{B}").and(TAP), effects::target_creature_gets::<-2, -2>, "{B}, {T}: Target creature gets -2/-2 until end of turn.")
            .targets(&[targets::CREATURE])
            .condition(level_up::band_condition::<2, 3>),
        ability(cost("{B}").and(TAP), effects::target_creature_gets::<-4, -4>, "{B}, {T}: Target creature gets -4/-4 until end of turn.")
            .targets(&[targets::CREATURE])
            .condition(level_up::band_condition::<4, { i32::MAX }>),
    ],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<2, 3>, base_pt::<2, 2>, "LEVEL 2-3: 2/2"),
        static_ability(Layer::PtSet, level_up::this_in_band::<4, { i32::MAX }>, base_pt::<4, 4>, "LEVEL 4+: 4/4"),
    ],
    ..oracle::GUUL_DRAZ_ASSASSIN
};
