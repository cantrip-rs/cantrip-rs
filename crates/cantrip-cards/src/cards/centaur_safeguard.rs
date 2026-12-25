use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, you may gain 3 life." (CR 700.4, 603.10a, 119.3, 608.2d): its controller as it last was.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::may_gain_life_amount::<3>,
        "When this creature dies, you may gain 3 life.",
    )],
    ..oracle::CENTAUR_SAFEGUARD
};
