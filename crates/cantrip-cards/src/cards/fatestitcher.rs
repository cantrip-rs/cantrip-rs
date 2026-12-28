use cantrip_api::*;
use cantrip_mechanics::{choose, targets, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, choose::may_tap_or_untap_its_target, "{T}: You may tap or untap another target permanent.").targets(&[targets::OTHER_PERMANENT]),
        unearth::ability(mana("{U}"), "Unearth {U}"),
    ],
    labels: choose::TAP_OR_UNTAP,
    delayed: &[unearth::EXILE],
    ..oracle::FATESTITCHER
};
