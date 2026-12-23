use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

/// "{W}{B}, Pay 3 life: Regenerate this creature." (CR 701.19a, 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}{B}").and(life(3)),
        regenerate::this_effect,
        "{W}{B}, Pay 3 life: Regenerate this creature.",
    )],
    ..oracle::SENTRY_OF_THE_UNDERWORLD
};
