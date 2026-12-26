use cantrip_api::*;
use cantrip_mechanics::{effects, targets, transmute::transmute};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Discard", "discard your hand?", "Otherwise the spell is countered", "Discard your hand", "Let it be countered");

/// "Counter target spell unless its controller discards their hand" (CR 118.12a, 701.6a, 701.9a): the spell's controller is asked
/// as this resolves, and their whole hand goes if they accept. A player with no cards in hand is asked too, and may discard that empty
/// hand to keep the spell (the 2005-10-01 ruling). A spell that has left the stack in response is no longer a target (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let payer = g.controller(spell);
    if effects::ask_may(g, payer, item.object, Purpose::Ask(&ASK))? {
        g.discard_hand(payer);
    } else {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effect),
    abilities: &[transmute(
        mana("{1}{U}{B}"),
        "Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
    )],
    ..oracle::PERPLEX
};
