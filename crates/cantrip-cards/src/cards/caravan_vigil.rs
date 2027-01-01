use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may_enter, history, lands, library, select};
use cantrip_oracle as oracle;

const ONTO_BATTLEFIELD: Question = Question::new(
    "PutFoundLandOntoBattlefield",
    "put the land card onto the battlefield?",
    "It goes into your hand if you don't",
    "Put it onto the battlefield",
    "Put it into your hand",
);

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle. Morbid — You may put that card onto the
/// battlefield instead of putting it into your hand if a creature died this turn." (CR 701.23, 701.20a, 608.2c, 700.4.) Whether a creature
/// died is looked at as the spell resolves; without a death the card goes to the hand and nothing is asked. The land enters untapped.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if history::creatures_died_this_turn(g, None) == 0 {
        return lands::search_basic_land_to_hand(g, you, item.object);
    }
    let found = library::search(g, you, you, item.object, SearchDestination::Found, select::BASIC_LAND_CARD)?;
    if let Some(&land) = found.first() {
        g.reveal(you, &[land]);
        if ask_may_enter(g, you, item.object, &[(land, you)], Purpose::Ask(&ONTO_BATTLEFIELD))? {
            g.put_onto_battlefield_and_into_hand(&[(land, you, false, you)], &[], MoveReason::Search, true)?;
        } else {
            g.put_onto_battlefield_and_into_hand(&[], &[land], MoveReason::Search, true)?;
        }
    }
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::CARAVAN_VIGIL };
