use cantrip_api::*;
use cantrip_mechanics::triggers::SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE,
        effects::tap_targets,
        "Whenever a Samurai or Warrior you control attacks alone, tap target creature you don't control.",
    )
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL])],
    ..oracle::IMPERIAL_SUBDUER
};
