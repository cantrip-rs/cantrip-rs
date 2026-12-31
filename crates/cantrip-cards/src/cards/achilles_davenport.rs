use cantrip_api::*;
use cantrip_mechanics::{freerunning, lands, statics};
use cantrip_oracle as oracle;

/// Menace is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    ways: &[freerunning::way(mana("{U}{B}"), "Freerunning {U}{B}")],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Assassin) }>,
        statics::plus_pt::<1, 1>,
        "Other Assassins you control get +1/+1.",
    )],
    ..oracle::ACHILLES_DAVENPORT
};
