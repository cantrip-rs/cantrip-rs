use cantrip_api::*;
use cantrip_mechanics::{attach, targets, TAP_AN_UNTAPPED_CREATURE};
use cantrip_oracle as oracle;

/// "{1}, Tap an untapped creature you control: Untap enchanted creature." (CR 602.2b): no {T} symbol, so a creature that
/// came under your control this turn may be tapped for it (CR 302.6), the enchanted creature too.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(
        cost("{1}").and(TAP_AN_UNTAPPED_CREATURE),
        attach::untap_enchanted,
        "{1}, Tap an untapped creature you control: Untap enchanted creature.",
    )],
    ..oracle::AURA_OF_DOMINION
};
