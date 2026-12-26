use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You choose a creature card from it. That player discards that card. Scry 1."
/// (CR 701.9a, 701.20a, 701.22a): nothing is chosen or discarded if the target is no longer legal (CR 608.2b), or if the hand
/// holds no creature card; the scry happens either way.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(&*g, item, 0) {
        hand::discard_chosen_from_revealed_hand(g, item, player, Purpose::TakeFromHand, |q, card| q.chars(card).is(CardType::Creature))?;
    }
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    ..oracle::HARSH_SCRUTINY
};
