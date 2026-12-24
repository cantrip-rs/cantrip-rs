use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals cards from the top of their library until four land cards are revealed. That player puts all cards
/// revealed this way into their graveyard." The target's cards are revealed down to the fourth land (or the whole library, when
/// it holds fewer) and go to the graveyard together; a target that is no longer legal reveals nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let (found, rest) = library::reveal_until_n(g, player, 4, &|q, card| q.chars(card).is(CardType::Land));
    let revealed: Vec<ObjectId> = rest.into_iter().chain(found).collect();
    g.put_into_graveyard(&revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::MIND_FUNERAL };
