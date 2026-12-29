use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{U}, {T}: You may tap or untap another target creature" (CR 602.2, 701.26, 608.2d): the target is chosen as the ability is
        // activated, and as it resolves its controller chooses Tap, Untap or Do nothing (`choose::may_tap_or_untap_target`).
        ability(
            cost("{U}").and(TAP),
            |g, item| choose::may_tap_or_untap_target(g, item, item.ability.card),
            "{U}, {T}: You may tap or untap another target creature.",
        )
        .targets(&[targets::OTHER_CREATURE]),
        // "Landfall — Whenever a land you control enters, you may untap this creature" (CR 603.2, 608.2d): the shared
        // `effects::may_untap_self` asks the controller and untaps only if they say yes.
        triggered(
            triggers::LANDFALL,
            effects::may_untap_self,
            "Landfall \u{2014} Whenever a land you control enters, you may untap this creature.",
        ),
    ],
    labels: choose::TAP_OR_UNTAP,
    ..oracle::TIDEFORCE_ELEMENTAL
};
