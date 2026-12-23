use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{targets, top_of_library, triggers};
use cantrip_oracle as oracle;

const LOOK: Question = Question::new(
    "LookAtTopOfOpponentsLibrary",
    "look at the top card of target opponent's library?",
    "If you do, you may put that card on the bottom of their library",
    "Look",
    "Don't look",
);

const BOTTOM: Question = Question::new(
    "PutOpponentsTopOnBottom",
    "put that card on the bottom of their library?",
    "If you don't, it stays on top of their library",
    "Bottom",
    "Stay on top",
);

/// "At the beginning of your upkeep, you may look at the top card of target opponent's library. If you do, you may put that card
/// on the bottom of that player's library": the look is the first "may", and the bottom is asked only once the
/// card has been looked at. With the target no longer legal, or the library empty, nothing is asked (CR 608.2b, 609.3).
fn look_at_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(&top) = top_of_library(g, opponent, 1).first() else { return Ok(()) };
    if !ask_may(g, item.controller, item.object, Purpose::Ask(&LOOK))? {
        return Ok(());
    }
    g.look_at(item.controller, &[top]);
    if ask_may(g, item.controller, item.object, Purpose::Ask(&BOTTOM))? {
        g.put_into_library(&[top], LibraryPlace::Bottom);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        look_at_the_top_card,
        "At the beginning of your upkeep, you may look at the top card of target opponent's library. If you do, you may put that card on the bottom of that player's library.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::PRECOGNITION
};
