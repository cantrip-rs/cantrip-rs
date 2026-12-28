use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(triggers::THIS_ENTERS, choose::may_tap_or_untap_its_target, "When this creature enters, you may tap or untap target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::BOUNDING_KRASIS
};
