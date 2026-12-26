use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// The Adventure (CR 716): Plant Beans, "You may play an additional land this turn."
pub static PLANT_BEANS: CardDef = CardDef { spell: spell(&[], effects::play_an_additional_land_this_turn), ..oracle::PLANT_BEANS };

pub static CARD: CardDef = CardDef { adventure: Some(&PLANT_BEANS), ..oracle::BEANSTALK_WURM };

pub static EXTRA: &[&CardDef] = &[&PLANT_BEANS];
