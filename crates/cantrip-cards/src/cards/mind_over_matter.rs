use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target artifact, creature, or land" (CR 701.26, 608.2d): Tap, Untap or Do nothing, chosen as the ability resolves.
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    choose::may_tap_or_untap_target(g, item, item.ability.card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[ability(discard_cards(1), tap_or_untap, "Discard a card: You may tap or untap target artifact, creature, or land.")
        .targets(&[targets::ARTIFACT_CREATURE_OR_LAND])],
    ..oracle::MIND_OVER_MATTER
};
