use cantrip_api::*;
use cantrip_mechanics::{effects, madness, triggers};
use cantrip_oracle as oracle;

/// Asked about this creature itself, so the question names what would be sacrificed.
static SACRIFICE: Question = Question::new("Sacrifice", "sacrifice it?", "", "Sacrifice it", "Don't sacrifice").no_default();

/// "You may sacrifice this creature. If you do, return the discarded card from your graveyard to your hand." (CR 608.2d, 701.21a,
/// 118.12): its controller is asked as the trigger resolves, whatever has become of the card, and it returns only if they
/// sacrificed this creature and it is in their graveyard then. One still in exile by its madness (CR 702.35a), or that has left the
/// graveyard since (CR 400.7), stays where it is; one its madness ability has put into the graveyard uncast is found (CR 400.7k).
fn sacrifice_to_return_discarded(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(discarded) = item.subject else { return Ok(()) };
    let sacrificed = g.can_sacrifice(item.controller, item.object)
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(item.controller, &[item.object]).is_empty();
    let card = madness::discarded_card_now(g, discarded);
    if sacrificed && is_live(g, card) && g.obj(card).zone == Zone::graveyard(item.controller) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DISCARD,
        sacrifice_to_return_discarded,
        "Whenever you discard a card, you may sacrifice this creature. If you do, return the discarded card from your graveyard to your hand.",
    )],
    ..oracle::PITCHSTONE_WALL
};
