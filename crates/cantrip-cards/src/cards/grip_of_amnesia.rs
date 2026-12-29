use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Exile", "exile your graveyard?", "Otherwise the spell is countered", "Exile your graveyard", "Let it be countered");

/// "Counter target spell unless its controller exiles all cards from their graveyard. Draw a card." (CR 118.12a, 701.6a, 121.1): the
/// spell's controller may choose to exile the cards of an empty graveyard too (the ruling), so they are asked whatever is in it.
/// The card is drawn either way; with its one target gone the spell doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    if effects::ask_may(g, its_controller, item.object, Purpose::Ask(&ASK))? {
        let cards: Vec<ObjectId> = g.state().graveyard_cards(its_controller).collect();
        g.exile_all(&cards);
    } else {
        g.counter(spell);
    }
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::GRIP_OF_AMNESIA };
