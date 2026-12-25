use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::untap_targets, "When this creature enters, untap target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::HYRAX_TOWER_SCOUT
};
