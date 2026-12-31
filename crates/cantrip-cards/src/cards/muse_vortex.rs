use cantrip_api::*;
use cantrip_mechanics::{choose, library, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top X cards of your library. You may cast an instant or sorcery spell with mana value X or less from among them
/// without paying its mana cost. Then put the exiled instant and sorcery cards that weren't cast this way into your hand and the
/// rest on the bottom of your library in a random order" (CR 608.2g, 118.9, 601.3e). The one spell that may be cast is cast
/// as this resolves, and is judged as the spell it would be: an Adventure of a creature card is a sorcery or an
/// instant. What is still in exile afterward goes to the hand or the bottom, by its type.
fn exile_top_x_and_cast_one_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = item.x;
    let top = top_of_library(g, you, x as usize);
    let moved = g.exile_all(&top);
    let exiled = library::still_exiled(g, &moved);
    g.end_sentence();
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &exiled, 1, terms, |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        way.mana_value <= x && (spell.is(CardType::Instant) || spell.is(CardType::Sorcery))
    })?;
    g.end_sentence();
    let left = library::still_exiled(g, &exiled);
    let (spells, rest): (Vec<ObjectId>, Vec<ObjectId>) =
        left.into_iter().partition(|&c| g.chars(c).is(CardType::Instant) || g.chars(c).is(CardType::Sorcery));
    g.return_to_hand(&spells);
    library::rest_of_exiled_to_bottom_in_random_order(g, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_top_x_and_cast_one_free),
    ..oracle::MUSE_VORTEX
};
