use cantrip_api::*;
use cantrip_mechanics::{devotion, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature you own dies" (CR 700.4, 603.10a, 108.3): a creature other than this one that its ability's controller
/// owns, whoever controlled it, a token too (the ruling). The ability is about it.
fn another_creature_you_own_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::Another, event, |q, old| {
        q.chars(old).is(CardType::Creature) && q.obj(old).owner == me.controller
    })?;
    Fired::about(Target::Object(old))
}

static PAY_THREE: Question = Question::new("PayLife", "pay {cost} so that the creature that died doesn't return to its owner's hand?", "", "Pay {cost}", "Don't pay");

/// "Return it to your hand unless target opponent pays 3 life." (CR 118.12a, 119.4, 400.7e): the opponent is asked as the ability
/// resolves, a token or a card that has left the graveyard too (the rulings); unpaid, the card in the graveyard it went to returns.
fn return_it_unless_they_pay_three_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    if g.may_pay(g.item_asker(item, opponent), item.object, Cost::pay_life(3), &PAY_THREE)? {
        return Ok(());
    }
    if let Target::Object(creature) = item.subject {
        let cards = g.found_all_after_move(creature);
        g.return_to_hand(&cards);
    }
    Ok(())
}

/// Indestructible is in the content JSON.
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ (1 << Color::White as u8) | (1 << Color::Black as u8) }, 7>(
        "As long as your devotion to white and black is less than seven, Athreos isn't a creature.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_creature_you_own_dies),
        return_it_unless_they_pay_three_life,
        "Whenever another creature you own dies, return it to your hand unless target opponent pays 3 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ATHREOS_GOD_OF_PASSAGE
};
