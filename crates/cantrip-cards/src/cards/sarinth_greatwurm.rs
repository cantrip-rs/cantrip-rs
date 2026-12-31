use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::a_land_enters};
use cantrip_oracle as oracle;

/// "Whenever a land enters, create a tapped Powerstone token." (CR 603.1, CR 111.10h) The token is made under the controller
/// of the Greatwurm, whoever controls the land that entered.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_land_enters),
        |g, item| tokens::create_tapped_powerstone(g, item.controller),
        "Whenever a land enters, create a tapped Powerstone token.",
    )],
    ..oracle::SARINTH_GREATWURM
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
