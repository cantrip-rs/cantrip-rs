use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                TAP,
                choose::may_tap_or_untap_its_target,
                "{T}: You may tap or untap target artifact an opponent controls.",
            )
            .targets(&[targets::ARTIFACT_AN_OPPONENT_CONTROLS]),
    ],
    labels: choose::TAP_OR_UNTAP,
    ..oracle::HYPERION_BLACKSMITH
};
