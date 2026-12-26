use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// The Adventure (CR 716): Till and Tend.
pub static TILL_AND_TEND: CardDef = CardDef { spell: spell(&[], effects::play_an_additional_land_this_turn), ..oracle::TILL_AND_TEND };

pub static CARD: CardDef = CardDef { adventure: Some(&TILL_AND_TEND), ..oracle::BEORN_RELUCTANT_HOST };

pub static EXTRA: &[&CardDef] = &[&TILL_AND_TEND];
