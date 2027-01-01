use cantrip_api::*;
use cantrip_mechanics::{effects, top_of_library, triggers};
use cantrip_oracle as oracle;

const PUT: Question = Question::new(
    "PutRevealedCardForArbiter",
    "put the revealed card onto the battlefield?",
    "It enters with a manifestation counter on it and is an enchantment in addition to its other types",
    "Put it onto the battlefield",
    "Leave it on top",
);

/// "That permanent is an enchantment in addition to its other types" (CR 614.12, 205.1b): it is one as it enters, so constellation
/// sees it (the ruling), and stays one without the counter.
static AS_AN_ENCHANTMENT: EntersAs = EntersAs { adds_types: TypeSet::of(&[CardType::Enchantment]), ..EntersAs::NONE };

/// "Reveal the top card of your library. If it's an artifact, creature, or land card, you may put it onto the battlefield with a
/// manifestation counter on it" (CR 701.20a, 122.6): the card is revealed whatever it is, and stays on top if it is no such card or
/// its controller declines (the ruling). An empty library reveals nothing.
fn reveal_and_may_put_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.begin_effect_reveal(you, &[top]);
    let chars = g.chars(top);
    if [CardType::Artifact, CardType::Creature, CardType::Land].iter().any(|&t| chars.is(t)) && effects::ask_may_enter(g, you, item.object, &[(top, you)], Purpose::Ask(&PUT))? {
        g.put_all_onto_battlefield_becoming(&[(top, you)], item, &AS_AN_ENCHANTMENT, &[(CounterKind::Manifestation, 1)])?;
    }
    g.end_effect_reveal(&[top]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        reveal_and_may_put_onto_battlefield,
        "Inspired — Whenever this creature becomes untapped, reveal the top card of your library. If it's an artifact, creature, or land card, you may put it onto the battlefield with a manifestation counter on it. That permanent is an enchantment in addition to its other types.",
    )],
    ..oracle::ARBITER_OF_THE_IDEAL
};
