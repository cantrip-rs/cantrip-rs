use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, triggers::this_attacks),
        effects::untap_other_creatures_you_control,
        "Whenever this creature attacks, untap each other creature you control.",
    )],
    ..oracle::COPPERHORN_SCOUT
};
