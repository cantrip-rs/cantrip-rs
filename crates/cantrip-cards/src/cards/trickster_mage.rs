use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target artifact, creature, or land" (`choose::may_tap_or_untap_target`): the target chosen as the
/// ability goes on the stack, Tap, Untap or Do nothing as it resolves (CR 701.26, 608.2d).
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP).and(discard_cards(1)),
        tap_or_untap,
        "{U}, {T}, Discard a card: You may tap or untap target artifact, creature, or land.",
    )
    .targets(&[targets::ARTIFACT_CREATURE_OR_LAND])],
    labels: choose::TAP_OR_UNTAP,
    ..oracle::TRICKSTER_MAGE
};
