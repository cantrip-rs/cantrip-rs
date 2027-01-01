use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, ask_may_enter};
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{history, targets, top_of_library};
use cantrip_oracle as oracle;

const PUT_ONTO_BATTLEFIELD: Question = Question::new(
    "PutRevealedPermanentOntoBattlefield",
    "put the revealed permanent card onto the battlefield?",
    "If you don't, you may put it on the bottom of your library instead",
    "Put it onto the battlefield",
    "Don't",
);

const PUT_ON_BOTTOM: Question = Question::new(
    "PutRevealedCardOnBottom",
    "put the revealed card on the bottom of your library?",
    "The revealed card stays on top of your library if you don't",
    "Put it on the bottom",
    "Leave it on top",
);

/// "Reveal the top card of your library. If it's a permanent card, you may put it onto the battlefield. Otherwise, you may put it on the
/// bottom of your library." (CR 701.20a, 110.4a, 401.4.) The top card is revealed whatever it is, and stays revealed while the questions
/// about it are asked; an empty library reveals nothing. "Otherwise" covers a card that is not a permanent card and a permanent card left
/// off the battlefield alike (the ruling), one that can't enter among them (CR 608.2d), so either may go to the bottom; a card that goes nowhere stays on top.
fn reveal_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.begin_effect_reveal(you, &[top]);
    if targets::is_permanent_card(&g.chars(top)) && ask_may_enter(g, you, item.object, &[(top, you)], Purpose::Ask(&PUT_ONTO_BATTLEFIELD))? {
        g.put_onto_battlefield(top, you, false)?;
    } else if ask_may(g, you, item.object, Purpose::Ask(&PUT_ON_BOTTOM))? {
        g.arrange_library(you, &[], &[top]);
    }
    g.end_effect_reveal(&[top]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        reveal_top_card,
        "Revolt \u{2014} At the beginning of your end step, if a permanent left the battlefield under your control this turn, reveal the top card of your library. If it's a permanent card, you may put it onto the battlefield. Otherwise, you may put it on the bottom of your library.",
    )
    .condition(history::disappear)],
    ..oracle::AID_FROM_THE_COWL
};
