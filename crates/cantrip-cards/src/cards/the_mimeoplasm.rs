use cantrip_api::*;
use cantrip_mechanics::{choose, graveyards, select};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileTwoAsEnters",
    "exile two creature cards from graveyards?",
    "It enters as a copy of one of them, with additional +1/+1 counters equal to the power of the other. If you don't, it enters as itself",
    "Exile two cards",
    "Enter as itself",
);

/// "As The Mimeoplasm enters, you may exile two creature cards from graveyards. If you do, it enters as a copy of one of those cards with
/// a number of additional +1/+1 counters on it equal to the power of the other card" (CR 614.1c, 614.12a, 707.2): both cards and which of them it
/// copies are chosen before it enters, by the player it enters under. With fewer than two there is nothing to offer, and it
/// is not one of them itself when it enters from a graveyard. What the copied card enters with it enters with too, and the counters are
/// besides that (the rulings). A power below 0 adds none (CR 107.1b).
fn exile_two_and_copy_one(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let (entering, you) = (entry.object, entry.controller);
    let cards: Vec<ObjectId> = graveyards::creature_cards_in_graveyards(g).filter(|&card| card != entering).collect();
    if cards.len() < 2 || g.ask(you, RequestKind::May { source: entering, purpose: Purpose::Ask(&ASK) })? != Answer::Yes {
        return Ok(());
    }
    let chosen = choose::select(g, you, entering, Purpose::Exile, cards, select::creature_cards(select::exactly(2)))?;
    let exiled = g.exile_all(&chosen);
    let candidates = exiled.iter().map(|&card| Target::Object(card)).collect();
    let Some(Target::Object(copied)) = choose::one_target(g, you, entering, candidates, "card to enter as a copy of")? else { return Ok(()) };
    let values = g.copiable_values(copied);
    entry.enter_as_copy_of(copied, values, CopyAlso::NONE);
    if let Some(&other) = exiled.iter().find(|&&card| card != copied) {
        entry.counters[CounterKind::PlusOne as usize] += i32::from(g.chars(other).power.unwrap_or(0)).max(0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(exile_two_and_copy_one), ..oracle::THE_MIMEOPLASM };
