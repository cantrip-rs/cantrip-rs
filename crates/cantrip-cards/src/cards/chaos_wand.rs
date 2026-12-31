use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Target opponent exiles cards from the top of their library until they exile an instant or sorcery card. You may cast
/// that card without paying its mana cost. Then put the exiled cards that weren't cast this way on the bottom of that
/// library in a random order" (CR 701.13a, 608.2g, 118.9). The opponent's library is the one exiled from; the card is
/// cast by the Wand's controller (`effects::may_cast_without_paying`), and a card that is not cast, or cannot be, goes to the bottom with the
/// rest. A cast card has left exile, so the bottom step does not see it.
fn exile_until_instant_or_sorcery_then_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let (exiled, found) = library::exile_until(g, opponent, None, &library::instant_or_sorcery_card);
    if let Some(card) = found {
        g.end_sentence();
        effects::may_cast_without_paying(g, item.controller, card)?;
    }
    g.end_sentence();
    library::rest_of_exiled_to_bottom_in_random_order(g, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}, {T}"),
        exile_until_instant_or_sorcery_then_cast_it,
        "{4}, {T}: Target opponent exiles cards from the top of their library until they exile an instant or sorcery card. You may cast that card without paying its mana cost. Then put the exiled cards that weren't cast this way on the bottom of that library in a random order.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::CHAOS_WAND
};
