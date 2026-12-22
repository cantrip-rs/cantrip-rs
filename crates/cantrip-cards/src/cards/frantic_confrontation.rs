use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Target creature you control gets +X/+0 and gains first strike and trample until end of turn.
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effects::target_creature_gets_x_power_first_strike_and_trample),
    ..oracle::FRANTIC_CONFRONTATION
};
