use cantrip_api::*;
use cantrip_mechanics::{choose, effects};
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[
        triggered(triggers::THIS_ENTERS_OR_LEAVES, choose::may_tap_or_untap_its_target, "When Sewer-veillance Cam enters or leaves the battlefield, you may tap or untap target creature.")
            .targets(&[targets::CREATURE]),
        ability(cost("{3}{U}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{3}{U}, Sacrifice Sewer-veillance Cam: Draw two cards."),
    ],
    ..oracle::SEWER_VEILLANCE_CAM
};
