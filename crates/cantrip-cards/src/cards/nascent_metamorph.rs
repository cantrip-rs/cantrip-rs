use cantrip_api::*;
use cantrip_mechanics::{copy, library, targets, triggers::THIS_ATTACKS_OR_BLOCKS};
use cantrip_oracle as oracle;

/// "Target opponent reveals cards from the top of their library until they reveal a creature card. This creature becomes a copy
/// of that card until end of turn. Then that player puts all cards revealed this way on the bottom of their library in a random
/// order." (CR 701.20, 707.2, 401.4): the revealed cards stay in the library until they are put on the bottom together. Nothing
/// is copied when no creature card is revealed, and nothing happens if the opponent is no longer a legal target (CR 608.2b).
fn reveal_until_creature_and_become_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let (found, rest) = library::reveal_until(g, opponent, &|q, card| q.chars(card).is(CardType::Creature));
    if let Some(card) = found {
        let values = g.copiable_values(card);
        copy::become_copies(g, item.object, &[item.object], values, values, Duration::EndOfTurn);
    }
    let revealed: Vec<ObjectId> = found.into_iter().chain(rest).collect();
    library::rest_to_bottom_in_random_order(g, opponent, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS_OR_BLOCKS, reveal_until_creature_and_become_copy, "Whenever this creature attacks or blocks, target opponent reveals cards from the top of their library until they reveal a creature card. This creature becomes a copy of that card until end of turn. Then that player puts all cards revealed this way on the bottom of their library in a random order.")
        .targets(&[targets::OPPONENT])],
    ..oracle::NASCENT_METAMORPH
};
