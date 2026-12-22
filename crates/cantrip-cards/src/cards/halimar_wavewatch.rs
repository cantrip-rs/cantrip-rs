use cantrip_api::*;
use cantrip_mechanics::statics::{base_pt, have_landwalk};
use cantrip_mechanics::{lands, level_up};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{2}"), "Level up {2}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 4>, base_pt::<0, 6>, "LEVEL 1-4: 0/6"),
        static_ability(Layer::PtSet, level_up::this_in_band::<5, { i32::MAX }>, base_pt::<6, 6>, "LEVEL 5+: 6/6"),
        static_ability(
            Layer::Ability,
            level_up::this_in_band::<5, { i32::MAX }>,
            have_landwalk::<{ lands::sub(Subtype::Island) }>,
            "LEVEL 5+: Islandwalk",
        ),
    ],
    keywords: Keywords::NONE,
    ..oracle::HALIMAR_WAVEWATCH
};
