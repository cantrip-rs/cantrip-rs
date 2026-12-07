use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Five activated abilities (CR 602.2): "{1}: Untap this artifact." (no {T}, so it can be used while the Staff is
/// tapped), and four with {T} in the cost - gain 1 life, untap target creature, tap target creature, draw a card.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}"), effects::untap_self, "{1}: Untap this artifact."),
        ability(cost("{2}").and(TAP), effects::gain_one_life, "{2}, {T}: You gain 1 life."),
        ability(cost("{3}").and(TAP), effects::untap_targets, "{3}, {T}: Untap target creature.")
            .targets(&[targets::CREATURE]),
        ability(cost("{4}").and(TAP), effects::tap_targets, "{4}, {T}: Tap target creature.")
            .targets(&[targets::CREATURE]),
        ability(cost("{5}").and(TAP), |g, item| effects::draw(g, item, 1), "{5}, {T}: Draw a card."),
    ],
    ..oracle::STAFF_OF_DOMINATION
};
