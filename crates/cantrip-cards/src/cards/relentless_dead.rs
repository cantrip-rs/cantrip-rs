use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY_TO_RETURN_IT: Question =
    Question::new("ReturnToHand", "pay {cost} to return {subject} to its owner's hand?", "It died", "Pay {cost}", "Leave it");

const PAY_X_TO_RETURN: Question =
    Question::new("ReturnToBattlefield", "pay {X} to return the target creature card?", "Pay X equal to its mana value", "Pay {cost}", "Don't pay")
        .no_default();

/// "When this creature dies, you may pay {B}. If you do, return it to its owner's hand." (CR 118.12, 400.7e): the card it
/// became in the graveyard, if it is still there.
fn pay_b_to_return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{B}"), &PAY_TO_RETURN_IT)? {
        effects::return_what_it_became_to_hand(g, item)?;
    }
    Ok(())
}

/// "When this creature dies, you may pay {X}. If you do, return another target Zombie creature card with mana value X from
/// your graveyard to the battlefield." (CR 107.3f, 115.1): X is chosen as the ability resolves (the ruling), so the card is
/// targeted by what it is and returned only where the X paid is its mana value, judged then (CR 608.2b).
fn pay_x_to_return_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let Some(x) = g.may_pay_x(g.item_asker(item, item.controller), item.object, cost("{X}"), PayX::ANY, &PAY_X_TO_RETURN)? else {
        return Ok(());
    };
    if g.mana_value(card) == x {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

/// "Another target Zombie creature card" (CR 115.1, 400.7e): in your graveyard, not this creature nor the card it became.
fn another_zombie_creature_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::another_card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Zombie])
}

/// Menace is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, pay_b_to_return_it, "When this creature dies, you may pay {B}. If you do, return it to its owner's hand."),
        triggered(triggers::THIS_DIES, pay_x_to_return_the_target, "When this creature dies, you may pay {X}. If you do, return another target Zombie creature card with mana value X from your graveyard to the battlefield.")
            .targets(&[target(another_zombie_creature_card)]),
    ],
    ..oracle::RELENTLESS_DEAD
};
