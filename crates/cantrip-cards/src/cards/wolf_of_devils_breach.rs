use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{choose_from_hand, damage_target, hand, targets};
use cantrip_oracle as oracle;

/// "You may pay {1}{R} and discard a card" (CR 118.12): asked only while the controller has a card in hand, since the discard
/// cannot be made without one (how many cards a hand holds is no secret, CR 402.3). Declining pays nothing and discards nothing.
const PAY_AND_DISCARD: Question = Question::new(
    "PayAndDiscard",
    "pay {1}{R} and discard a card?",
    "Otherwise this creature deals no damage",
    "Pay {1}{R} and discard",
    "Don't pay",
)
.no_default();

/// "Whenever this creature attacks, you may pay {1}{R} and discard a card. If you do, this creature deals damage to target creature
/// or planeswalker equal to the discarded card's mana value." The target is chosen as the trigger goes on the stack, and the ability
/// does nothing (no payment, no discard) when that target is no longer legal (CR 608.2b). The discard is chosen on resolution (CR
/// 701.9a); the damage is the mana value the discarded card has where it went, 0 when that is undefined (CR 202.3, 701.9c).
fn pay_and_discard_to_deal_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    if g.state().zone(Zone::hand(player)).len() == 0 {
        return Ok(());
    }
    if !g.may_pay(g.item_asker(item, player), item.object, cost("{1}{R}"), &PAY_AND_DISCARD)? {
        return Ok(());
    }
    let chosen = choose_from_hand(g, player, item.object, 1)?;
    let discarded = g.discard_together(&chosen);
    if let Some(&card) = discarded.first() {
        let amount = if hand::discarded_chars(&*g, card).is_some() { g.mana_value(card) } else { 0 };
        damage_target(g, item, 0, amount);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, pay_and_discard_to_deal_damage, "Whenever this creature attacks, you may pay {1}{R} and discard a card. If you do, this creature deals damage to target creature or planeswalker equal to the discarded card's mana value.")
        .targets(&[targets::CREATURE_OR_PLANESWALKER])],
    ..oracle::WOLF_OF_DEVILS_BREACH
};
