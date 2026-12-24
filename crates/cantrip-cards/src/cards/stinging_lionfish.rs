use cantrip_api::*;
use cantrip_mechanics::triggers::FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target nonland permanent" (`choose::may_tap_or_untap_target`): the target chosen as the trigger goes on the
/// stack, and as it resolves its controller chooses Tap, Untap or Do nothing (CR 608.2d); nothing if the target is no longer legal
/// (CR 608.2b).
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(
        FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
        tap_or_untap,
        "Whenever you cast your first spell during each opponent's turn, you may tap or untap target nonland permanent.",
    )
    .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::STINGING_LIONFISH
};
