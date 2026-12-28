use cantrip_api::*;
use cantrip_mechanics::triggers::{DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, YOU_ATTACK};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToCantBeBlocked", "pay {cost} so target creature can't be blocked this turn?", "", "Pay {cost}", "Don't pay");

/// "That player loses 1 life and mills a card, then you gain 1 life and scry 1" (CR 119.3, 701.17a, 701.22): the damaged player is
/// the event's subject, and the halves of the sentence happen in order (CR 608.2c).
fn damaged_player_loses_life_and_mills(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.lose_life(player, 1);
    let _ = g.mill(player, 1);
    g.end_sentence();
    effects::gain_life_and_scry::<1, 1>(g, item)
}

/// "Whenever you attack, you may pay {2}. If you do, target creature can't be blocked this turn" (CR 508.1m, 118.12, 509.1b): the
/// target is chosen as the trigger goes on the stack (CR 603.3d), before the payment; the payment is asked as it resolves, and
/// paying it gives the target the effect (`effects::target_creature_cant_be_blocked_this_turn`). Declining does nothing.
fn pay_so_target_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY)? {
        effects::target_creature_cant_be_blocked_this_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            damaged_player_loses_life_and_mills,
            "Whenever Krydle deals combat damage to a player, that player loses 1 life and mills a card, then you gain 1 life and scry 1.",
        ),
        triggered(
            YOU_ATTACK,
            pay_so_target_cant_be_blocked,
            "Whenever you attack, you may pay {2}. If you do, target creature can't be blocked this turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::KRYDLE_OF_BALDURS_GATE
};
