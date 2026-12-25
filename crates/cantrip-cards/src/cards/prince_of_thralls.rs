use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a permanent an opponent controls is put into a graveyard" (CR 603.6c, 603.10a): any permanent, a token too, by who last
/// controlled it, not by whose graveyard it went to (the 2008-10-01 rulings).
fn opponents_permanent_put_into_a_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying_under_an_opponent(q, me, event, |_, _| true)
}

const PAY_LIFE: Question = Question::new("Pay", "pay 3 life?", "If you don't, that card is put onto the battlefield under an opponent's control", "Pay 3 life", "Don't pay");

/// "Put that card onto the battlefield under your control unless that opponent pays 3 life" (CR 118.12a, 119.4): the last controller may
/// pay whether or not the card is still there to return (the rulings), and a player with less than 3 life can't.
fn return_that_card_unless_they_pay(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = item.subject.object() else { return Ok(()) };
    let they = PlayerId(item.data[0] as u8);
    if !g.may_pay(g.item_asker(item, they), item.object, life(3), &PAY_LIFE)? {
        effects::return_what_it_became_under(g, permanent, item.controller, &[])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, opponents_permanent_put_into_a_graveyard),
        return_that_card_unless_they_pay,
        "Whenever a permanent an opponent controls is put into a graveyard, put that card onto the battlefield under your control unless that opponent pays 3 life.",
    )],
    ..oracle::PRINCE_OF_THRALLS
};
