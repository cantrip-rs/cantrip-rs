use cantrip_api::*;
use cantrip_mechanics::{effects, library, storm};
use cantrip_oracle as oracle;

/// "Exile an instant or sorcery card with mana value 3 or less from your graveyard at random. You may cast it without paying its mana
/// cost. If that spell would be put into a graveyard, exile it instead." (CR 701.13a, 118.9, 608.2g, 614.1a): it is cast as this
/// resolves, so it resolves before the spell under this one does. One that is not cast stays exiled.
fn exile_one_at_random_and_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g
        .graveyard_of(item.controller)
        .into_iter()
        .filter(|&card| {
            let chars = g.chars(card);
            (chars.is(CardType::Instant) || chars.is(CardType::Sorcery)) && g.mana_value(card) <= 3
        })
        .collect();
    let Some(card) = library::random_of(g, &cards) else { return Ok(()) };
    let exiled = g.exile(card);
    g.end_sentence();
    if library::is_still_exiled(g, exiled) {
        effects::may_cast_card(g, item, exiled, Some(ManaCost::ZERO), false, ExileInstead::Spell)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_one_at_random_and_may_cast_it),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::STORM_OF_MEMORIES
};
