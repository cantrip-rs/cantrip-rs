use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "When this creature dies, create a tapped Powerstone token." (CR 700.4, 603.10a, 111.10h): the ability is the creature's own, so
/// the Powerstone is made under the controller the creature had when it died.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        |g, item| tokens::create_tapped_powerstone(g, item.controller),
        "When this creature dies, create a tapped Powerstone token.",
    )],
    ..oracle::POWERSTONE_ENGINEER
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
