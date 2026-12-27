use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToCopy", "pay {cost}? {subject}'s controller creates a token that's a copy of it", "", "Pay {cost}", "Don't pay");

/// "Another nontoken creature" (CR 109.1): any player's, but this one.
fn another_nontoken_creature_enters(q: &dyn Query, me: ObjectId, event: &Event) -> Option<Fired> {
    triggers::a_nontoken_creature_enters(q, me, event).filter(|fired| fired.subject != Target::Object(me))
}

/// "You may pay {1}{G}. If you do, that creature's controller creates a token that's a copy of that creature" (CR 118.12, 608.2h, 707.2):
/// a creature that has left is copied as it last was, under the player who last controlled it.
fn pay_for_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), creature, cost("{1}{G}"), &PAY)? {
        return Ok(());
    }
    g.create_token_copies_of(g.copiable_values(creature), g.controller(creature), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, another_nontoken_creature_enters),
        pay_for_a_copy,
        "Whenever another nontoken creature enters, you may pay {1}{G}. If you do, that creature's controller creates a token that's a copy of that creature.",
    )],
    ..oracle::BRAMBLE_SOVEREIGN
};
