use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}").and(TAP), choose::may_tap_or_untap_its_target, "{1}{U}, {T}: You may tap or untap target creature.")
        .targets(&[targets::CREATURE])],
    labels: choose::TAP_OR_UNTAP,
    ..oracle::STONYBROOK_ANGLER
};
