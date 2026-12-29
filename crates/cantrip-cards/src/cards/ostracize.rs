use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You choose a creature card from it. That player discards that card." (CR 701.20a,
/// 701.9a): the hand is revealed, and the creature card chosen is discarded. With no creature card in the hand nothing is asked
/// (CR 608.2d), and nothing happens if the opponent is no longer a legal target (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    hand::discard_chosen_from_revealed_hand_of_kind(g, item, opponent, Purpose::TakeFromHand, "creature", |q, c| q.chars(c).is(CardType::Creature))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::OSTRACIZE };
