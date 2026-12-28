use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_CREATURE_OR_LAND], choose::may_tap_or_untap_its_target),
    labels: choose::TAP_OR_UNTAP,
    ..oracle::TWIDDLE
};
