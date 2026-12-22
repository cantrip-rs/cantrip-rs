use cantrip_api::*;
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::this_gets_and_gains_deathtouch::<1, 0>,
        "You may exert this creature as it attacks. When you do, it gets +1/+0 and gains deathtouch until end of turn.",
    )],
    ..oracle::BITTERBLADE_WARRIOR
};
