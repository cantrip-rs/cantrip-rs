use cantrip_api::*;
use cantrip_mechanics::{choose, demonstrate, library};
use cantrip_oracle as oracle;

/// "Shuffle your library, then reveal cards from the top of it until you reveal a nonland card. Exile that card and put the rest
/// on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost" (CR 701.24,
/// 701.20, 701.13a, 401.4, 608.2g, 118.9). A library of lands alone is revealed whole and nothing is exiled. A card not cast
/// stays in exile. "You" on an opponent's copy is that opponent.
fn shuffle_reveal_exile_and_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.shuffle(you);
    let (found, rest) = library::reveal_until(g, you, &|q, card| !q.chars(card).is(CardType::Land));
    let exiled = found.map(|card| g.exile(card));
    library::rest_to_bottom_in_random_order(g, you, &rest);
    if let Some(card) = exiled.filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)) {
        choose::may_cast_free_card(g, you, item.object, card, u32::MAX, Purpose::CastFree)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], shuffle_reveal_exile_and_cast),
    abilities: &[demonstrate::trigger("Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it.)")],
    ..oracle::CREATIVE_TECHNIQUE
};
