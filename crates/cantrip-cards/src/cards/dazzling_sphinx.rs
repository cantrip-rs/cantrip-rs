use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player exiles cards from the top of their library until they
/// exile an instant or sorcery card. You may cast that card without paying its mana cost. Then that player puts the exiled
/// cards that weren't cast this way on the bottom of their library in a random order." (CR 701.13a, 608.2g, 118.9).
/// The card is cast before the rest go to the bottom; a library with no instant or sorcery is exiled whole and put back.
fn exile_until_an_instant_or_sorcery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let (exiled, found) = library::exile_until(g, player, None, &library::instant_or_sorcery_card);
    if let Some(card) = found {
        g.end_sentence();
        effects::may_cast_without_paying(g, item.controller, card)?;
    }
    g.end_sentence();
    library::rest_of_exiled_to_bottom_in_random_order(g, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        exile_until_an_instant_or_sorcery,
        "Whenever this creature deals combat damage to a player, that player exiles cards from the top of their library until they exile an instant or sorcery card. You may cast that card without paying its mana cost. Then that player puts the exiled cards that weren't cast this way on the bottom of their library in a random order.",
    )],
    ..oracle::DAZZLING_SPHINX
};
