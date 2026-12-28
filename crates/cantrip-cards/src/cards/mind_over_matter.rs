use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[ability(discard_cards(1), choose::may_tap_or_untap_its_target, "Discard a card: You may tap or untap target artifact, creature, or land.")
        .targets(&[targets::ARTIFACT_CREATURE_OR_LAND])],
    ..oracle::MIND_OVER_MATTER
};
