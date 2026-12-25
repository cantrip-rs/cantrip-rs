use cantrip_api::*;
use cantrip_mechanics::effects::may_exile_it;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileArenaRector",
    "exile Arena Rector to search your library for a planeswalker card?",
    "That card is put onto the battlefield, then your library is shuffled",
    "Exile it",
    "Don't",
);

fn planeswalker(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Planeswalker))
}

/// "A planeswalker card", which may be left unfound (CR 701.23b).
const PLANESWALKER_CARD: Selection = Selection::of(select::up_to(1), &[select::part(&(planeswalker as SelectFn), 0, "")]).called("planeswalker");

/// "When this creature dies, you may exile it. If you do, search your library for a planeswalker card, put it onto the battlefield,
/// then shuffle" (CR 603.10a, 608.2d, 118.12): exiled from the graveyard only if the player chose to and it is still there when the
/// ability resolves (`may_exile_it`); a quality search may be left unfound (CR 701.23b).
fn exile_it_to_put_a_planeswalker_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if may_exile_it(g, item, &ASK)? {
        library::find_to_battlefield(g, item.controller, item.object, PLANESWALKER_CARD, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_to_put_a_planeswalker_onto_the_battlefield,
        "When this creature dies, you may exile it. If you do, search your library for a planeswalker card, put it onto the battlefield, then shuffle.",
    )],
    ..oracle::ARENA_RECTOR
};
