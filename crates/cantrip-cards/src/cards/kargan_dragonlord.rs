use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_flying, have_trample};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{R}"), "Level up {R}"),
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn.")
            .condition(level_up::band_condition::<8, { i32::MAX }>),
    ],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<4, 7>, base_pt::<4, 4>, "LEVEL 4-7: 4/4"),
        static_ability(Layer::PtSet, level_up::this_in_band::<8, { i32::MAX }>, base_pt::<8, 8>, "LEVEL 8+: 8/8"),
        static_ability(Layer::Ability, level_up::this_in_band::<4, { i32::MAX }>, have_flying, "LEVEL 4+: Flying"),
        static_ability(Layer::Ability, level_up::this_in_band::<8, { i32::MAX }>, have_trample, "LEVEL 8+: Trample"),
    ],
    keywords: Keywords::NONE,
    ..oracle::KARGAN_DRAGONLORD
};
