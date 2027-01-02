use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, create a tapped Powerstone token." (CR 111.10h)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| tokens::create_tapped_powerstone(g, item.controller),
        "When this creature enters, create a tapped Powerstone token.",
    )],
    ..oracle::ARGOTHIAN_OPPORTUNIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
