use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, top_of_library, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealForCounterbalance",
    "reveal the top card of your library?",
    "If you do, counter that spell if it has the same mana value as the revealed card",
    "Reveal it",
    "Don't reveal",
);

/// "You may reveal the top card of your library. If you do, counter that spell if it has the same mana value as the revealed
/// card" (CR 701.20a, 202.3, 701.6a): the spell's mana value with its X, as it is or last was on the stack; the card's as it
/// is in the library, X as 0 and a split card's halves together. The card stays on top; an empty library reveals nothing.
fn reveal_and_counter_if_same_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let top = top_of_library(g, you, 1);
    let Some(&card) = top.first() else { return Ok(()) };
    if !ask_may(g, you, item.object, Purpose::Ask(&REVEAL))? {
        return Ok(());
    }
    g.reveal(you, &top);
    if g.mana_value(spell) == g.mana_value(card) {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell_about_it),
        reveal_and_counter_if_same_mana_value,
        "Whenever an opponent casts a spell, you may reveal the top card of your library. If you do, counter that spell if it has the same mana value as the revealed card.",
    )],
    ..oracle::COUNTERBALANCE
};
