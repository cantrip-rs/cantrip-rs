use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player discards their hand unless they pay 7 life." (CR 701.9a, 118.12, 608.2b): the targeted player, if still a legal
/// target as it resolves, chooses whether to pay 7 life (CR 118.12a; a player who can't pay it is not offered the choice). If they
/// don't pay, their whole hand is discarded together, nobody choosing. Paying the life is the player's own choice and does not
/// stop the spell.
fn target_player_discards_hand_unless_pays_seven_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, player), item.object, Cost::pay_life(7), &PAY_QUESTION)? {
        g.discard_hand(player);
    }
    Ok(())
}

static PAY_QUESTION: Question = Question::new(
    "Pay",
    "pay {cost}, or discard your hand?",
    "",
    "Pay {cost}",
    "Discard your hand",
);

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_discards_hand_unless_pays_seven_life),
    ..oracle::TYRANNIZE
};
