use cantrip_api::*;
use cantrip_mechanics::{soulbond, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its two triggered abilities.
    abilities: &soulbond::SOULBOND,
    // "As long as this creature is paired with another creature, each of those creatures gets +2/+2." (CR 702.95b pairs them; CR 613.4c, layer 7c).
    statics: &[static_ability(
        Layer::PtModify,
        soulbond::each_of_the_pair,
        statics::plus_pt::<2, 2>,
        "As long as this creature is paired with another creature, each of those creatures gets +2/+2.",
    )],
    ..oracle::DRUIDS_FAMILIAR
};
