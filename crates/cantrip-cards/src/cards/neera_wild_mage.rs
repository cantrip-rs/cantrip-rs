use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, triggers};
use cantrip_oracle as oracle;

const PUT_ON_BOTTOM: Question = Question::new(
    "Bottom", "put it on the bottom of its owner's library?", "If you don't, the spell resolves as usual", "Bottom", "Don't",
);

/// "Whenever you cast a spell, you may put it on the bottom of its owner's library. If you do, reveal cards from the top of your
/// library until you reveal a nonland card. You may cast that card without paying its mana cost. Then put all revealed cards not
/// cast this way on the bottom of your library in a random order." (CR 603.2, 601.2i, 701.20, 608.2g, 401.4). The spell is the
/// trigger's subject (`you_cast_a_spell_about_it`). A spell put on the bottom leaves the stack without being countered (CR 400.3),
/// so it is not cast; the revealed nonland card, if cast, is cast from the library where it was revealed, and the other revealed
/// cards, the lands among them, and that card if it is not cast all go to the bottom in a random order (CR 401.4). A library
/// with no nonland card reveals every card, and every one goes back.
fn bottom_the_spell_and_cast_the_first_nonland_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(spell) = item.subject.object() else { return Ok(()) };
    // A spell countered or resolved in response can't be put anywhere, so there is no "if you do" (CR 608.2d).
    if !is_live(g, spell) || !effects::ask_may(g, you, item.object, Purpose::Ask(&PUT_ON_BOTTOM))? {
        return Ok(());
    }
    g.remove_spell(spell, CounterTo::LibraryBottom);
    let (found, rest) = library::reveal_until(g, you, &|q, card| !q.chars(card).is(CardType::Land));
    if let Some(card) = found {
        choose::cast_up_to_free(g, you, item.object, &[card], 1)?;
    }
    let mut revealed = rest;
    revealed.extend(found);
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_about_it),
        bottom_the_spell_and_cast_the_first_nonland_card,
        "Whenever you cast a spell, you may put it on the bottom of its owner's library. If you do, reveal cards from the top of your library until you reveal a nonland card. You may cast that card without paying its mana cost. Then put all revealed cards not cast this way on the bottom of your library in a random order. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::NEERA_WILD_MAGE
};
