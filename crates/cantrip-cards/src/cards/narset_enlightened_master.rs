use cantrip_api::*;
use cantrip_mechanics::{library, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top four cards of your library. Until end of turn, you may cast noncreature spells from among those cards without
/// paying their mana costs" (CR 601.3, 118.9, 514.2): a permission for the turn, so each is cast when its type may be cast (the
/// rulings), and a land is not cast. It is given for the cards that reached exile, whatever becomes of Narset. A creature card is
/// let be cast as an instant or sorcery only, its Adventure or back face; its noncreature permanent back face is not let be cast.
fn exile_four_and_cast_noncreature_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 4);
    let moved = g.exile_all(&top);
    g.end_sentence();
    for card in library::still_exiled(g, &moved) {
        let spells = if g.chars(card).is(CardType::Creature) { SpellsAllowed::InstantOrSorcery } else { SpellsAllowed::Any };
        g.allow_play(card, you, PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, spells, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        exile_four_and_cast_noncreature_this_turn,
        "Whenever Narset attacks, exile the top four cards of your library. Until end of turn, you may cast noncreature spells from among those cards without paying their mana costs.",
    )],
    ..oracle::NARSET_ENLIGHTENED_MASTER
};
