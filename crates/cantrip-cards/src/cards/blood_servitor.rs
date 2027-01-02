use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, create a Blood token." (CR 603.6a, 111.10g)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, |g, item| tokens::create_blood(g, item.controller), "When this creature enters, create a Blood token.")],
    ..oracle::BLOOD_SERVITOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
