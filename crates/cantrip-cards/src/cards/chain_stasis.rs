use cantrip_api::*;
use cantrip_mechanics::{choose, copy, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target creature" (CR 701.26a, 608.2d): the caster chooses Tap, Untap or Do nothing as it resolves.
/// "Then that creature's controller may pay {2}{U}. If the player does, they may copy this spell and may choose a new target for
/// that copy" (CR 707.10, 707.10c): the creature's controller, not the caster, pays, chooses whether to copy, and
/// controls the copy.
fn tap_or_untap_then_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)?;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(creature);
    copy::may_pay_then_may_copy_this_spell(g, item, player, cost("{2}{U}"))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], tap_or_untap_then_copy),
    labels: choose::TAP_OR_UNTAP,
    ..oracle::CHAIN_STASIS
};
