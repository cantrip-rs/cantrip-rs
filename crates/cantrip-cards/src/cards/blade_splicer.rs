use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token." "Golems you control have first
/// strike." (CR 603.6a, 613.1f).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_phyrexian_golems::<1>,
        "When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Golem) }>,
        statics::have_first_strike,
        "Golems you control have first strike.",
    )],
    ..oracle::BLADE_SPLICER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
