use cantrip_api::*;
use cantrip_mechanics::library::may_search_to_top;
use cantrip_mechanics::{select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "You may search your library for a creature card, reveal it, then shuffle and put that card on top" is asked first (CR 701.23).
const SEARCH_CREATURE: Question = Question::new(
    "SearchLibrary",
    "search your library for a creature card?",
    "Reveal it, then shuffle and put that card on top of your library",
    "Search",
    "Don't search",
);

/// "Whenever you cast a [color] creature spell" (CR 603.2, 601.2i): a creature spell its controller casts that is `COLOR`, a word of
/// this permanent's own text (CR 612.2). Momir Vig prints it twice, for green and for blue; no other printed card uses it.
fn you_cast_a_creature_spell_of_color<const COLOR: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_cast_a_spell_of_color::<COLOR>(q, me, event)?;
    triggers::creature_spell_you_cast(q, me, event)
}

/// "You may search your library for a creature card, reveal it, then shuffle and put that card on top" (CR 701.23): asked first,
/// and a declined search shuffles nothing.
fn may_search_a_creature_to_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_search_to_top(g, item, &SEARCH_CREATURE, select::CREATURE_CARD)
}

/// "Reveal the top card of your library. If it's a creature card, put that card into your hand" (CR 701.20a, 400.3): the top card
/// is revealed whatever it is, and a creature card goes to the hand. Nothing happens from an empty library.
fn reveal_top_creature_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.reveal(you, &[top]);
    if g.chars(top).is(CardType::Creature) {
        g.return_to_hand_revealed(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_of_color::<{ Color::Green as u8 }>),
            may_search_a_creature_to_top,
            "Whenever you cast a green creature spell, you may search your library for a creature card, reveal it, then shuffle and put that card on top.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_of_color::<{ Color::Blue as u8 }>),
            reveal_top_creature_to_hand,
            "Whenever you cast a blue creature spell, reveal the top card of your library. If it's a creature card, put that card into your hand.",
        ),
    ],
    ..oracle::MOMIR_VIG_SIMIC_VISIONARY
};
