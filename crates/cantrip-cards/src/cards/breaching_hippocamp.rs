use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::untap_targets, "When this creature enters, untap another target creature you control.")
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::BREACHING_HIPPOCAMP
};
