use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token." "Golems you control get +1/+1."
/// (CR 603.6a, 111.1). The +1/+1 applies in layer 7c (CR 613.4c), to this creature too if it is a Golem.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_phyrexian_golems::<1>,
        "When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_of_subtype::<{ lands::sub(Subtype::Golem) }>,
        statics::plus_pt::<1, 1>,
        "Golems you control get +1/+1.",
    )],
    ..oracle::MASTER_SPLICER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
