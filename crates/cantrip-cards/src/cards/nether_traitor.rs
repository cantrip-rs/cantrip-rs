use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

static RETURN: Question =
    Question::new("ReturnToBattlefield", "pay {cost} to return {subject} from your graveyard to the battlefield?", "", "Pay {cost}", "Leave it");

/// "Whenever another creature is put into your graveyard from the battlefield" (CR 603.10a). The ability functions only while this card
/// is already in the graveyard, so "another" needs no check: the move that brings this card there looks back to the battlefield,
/// where the ability doesn't function, and neither its own death nor one at the same time triggers it.
fn a_creature_is_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying_into_your_graveyard(q, me, event, |q, old| q.chars(old).is(CardType::Creature))?;
    Fired::PLAIN
}

/// "You may pay {B}. If you do, return this card from your graveyard to the battlefield." (CR 118.12).
fn pay_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_return_this_to_the_battlefield(g, item, cost("{B}"), &RETURN, &[])
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_creature_is_put_into_your_graveyard),
        pay_to_return,
        "Whenever another creature is put into your graveyard from the battlefield, you may pay {B}. If you do, return this card from your graveyard to the battlefield.",
    )
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::NETHER_TRAITOR
};
