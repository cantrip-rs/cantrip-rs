use cantrip_api::*;
use cantrip_mechanics::{effects, graft::graft};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<5>),
    abilities: &[graft("Graft 5 (This creature enters with five +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)")],
    // "This creature can't attack or block." (CR 508.1c, 509.1b)
    keywords: Keywords::of(&[Keyword::CantAttack, Keyword::CantBlock]),
    ..oracle::VIGEAN_HYDROPON
};
