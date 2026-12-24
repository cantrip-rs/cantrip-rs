use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, top_of_library, triggers};
use cantrip_oracle as oracle;

const BOTTOM: Question = Question::new(
    "PutRevealedNonCreatureOnBottom",
    "put it on the bottom of your library?",
    "If you don't, it stays on top of your library",
    "Bottom",
    "Stay on top",
);

/// "Whenever an opponent casts a spell, reveal the top card of your library. If it's a creature card, put it onto the battlefield.
/// Otherwise, you may put that card on the bottom of your library." (CR 701.20a, 401.4): the bottom is asked only of a card
/// that did not enter the battlefield.
fn reveal_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&top) = top_of_library(g, item.controller, 1).first() else { return Ok(()) };
    g.reveal(item.controller, &[top]);
    if g.chars(top).is(CardType::Creature) {
        g.put_onto_battlefield_by(top, item.controller, false, item.controller)?;
    } else if ask_may(g, item.controller, item.object, Purpose::Ask(&BOTTOM))? {
        g.arrange_library(item.controller, &[], &[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        reveal_the_top_card,
        "Whenever an opponent casts a spell, reveal the top card of your library. If it's a creature card, put it onto the battlefield. Otherwise, you may put that card on the bottom of your library.",
    )],
    ..oracle::LURKING_PREDATORS
};
