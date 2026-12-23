use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring, top_of_library, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "Reveal",
    "reveal the top card of your library?",
    "A land card is put onto the battlefield tapped; any other card stays on top",
    "Reveal it",
    "Don't reveal it",
);

/// "You may reveal the top card of your library. If a land card is revealed this way, put it onto the battlefield tapped." (CR 608.2d,
/// 701.20a): a card that is no land stays where it is, and an empty library has nothing to reveal.
fn may_reveal_the_top_card_and_put_a_land_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    if effects::ask_may(g, you, item.object, Purpose::Ask(&REVEAL))? {
        g.reveal(you, &[top]);
        if g.chars(top).is(CardType::Land) {
            g.put_onto_battlefield(top, you, true)?;
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            the_ring::RING_TEMPTS_YOU_CHOOSING_ANOTHER,
            |g, item| effects::scry(g, item, 3),
            "Whenever the Ring tempts you, if you chose a creature other than Galadriel as your Ring-bearer, scry 3.",
        ),
        triggered(
            triggers::YOU_SCRY,
            may_reveal_the_top_card_and_put_a_land_onto_the_battlefield,
            "Whenever you scry, you may reveal the top card of your library. If a land card is revealed this way, put it onto the battlefield tapped.",
        ),
    ],
    ..oracle::GALADRIEL_OF_LOTHL_RIEN
};
