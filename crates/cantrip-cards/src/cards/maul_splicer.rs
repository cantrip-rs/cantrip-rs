use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create two 3/3 colorless Phyrexian Golem artifact creature tokens." (CR 603.6a, 111.1), then
/// "Golem creatures you control have trample." (CR 613.1f, layer 6).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_phyrexian_golems::<2>,
        "When this creature enters, create two 3/3 colorless Phyrexian Golem artifact creature tokens.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Golem) }>,
        statics::have_trample,
        "Golem creatures you control have trample.",
    )],
    ..oracle::MAUL_SPLICER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
