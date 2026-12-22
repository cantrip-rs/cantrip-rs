use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::{base_pt, have_vigilance};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{4}"), "Level up {4}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 3>, base_pt::<2, 6>, "LEVEL 1-3: 2/6"),
        static_ability(Layer::PtSet, level_up::this_in_band::<4, { i32::MAX }>, base_pt::<3, 10>, "LEVEL 4+: 3/10"),
        static_ability(Layer::Ability, level_up::this_in_band::<1, { i32::MAX }>, have_vigilance, "LEVEL 1+: Vigilance"),
    ],
    keywords: Keywords::NONE,
    ..oracle::IKIRAL_OUTRIDER
};
