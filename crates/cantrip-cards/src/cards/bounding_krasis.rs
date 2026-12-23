use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may tap or untap target creature." (`choose::may_tap_or_untap_target`): the target chosen as
/// the trigger goes on the stack, then Tap, Untap or Do nothing as it resolves.
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(triggers::THIS_ENTERS, tap_or_untap, "When this creature enters, you may tap or untap target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::BOUNDING_KRASIS
};
