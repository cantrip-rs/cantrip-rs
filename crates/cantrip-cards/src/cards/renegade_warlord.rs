use cantrip_api::*;
use cantrip_mechanics::{battle_cry, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        battle_cry::pump_other_attackers,
        "Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.",
    )],
    ..oracle::RENEGADE_WARLORD
};
