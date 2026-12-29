use cantrip_api::*;
use cantrip_mechanics::{morph, statics};
use cantrip_oracle as oracle;

/// Morph {1}{W} (CR 702.37). "Creatures you control get +0/+1" (CR 613.4c).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{W}")), "Morph {1}{W}")],
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creatures,
        statics::plus_pt::<0, 1>,
        "Creatures you control get +0/+1.",
    )],
    ..oracle::LUMITHREAD_FIELD
};
