use cantrip_api::*;
use cantrip_mechanics::each_opponent_sacrifices;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When Malfegor enters, discard your hand. Each opponent sacrifices a creature of their choice for each card discarded this way"
/// (CR 701.9a, 608.2c, 701.21a): the hand is discarded, and each opponent then sacrifices one creature for each card that left it,
/// none for an empty hand.
fn discard_your_hand_then_each_opponent_sacrifices_a_creature_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let discarded = g.discard_hand(item.controller).len() as u32;
    each_opponent_sacrifices(g, item.controller, item.object, discarded, |q, id| q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        discard_your_hand_then_each_opponent_sacrifices_a_creature_for_each,
        "When Malfegor enters, discard your hand. Each opponent sacrifices a creature of their choice for each card discarded this way.",
    )],
    ..oracle::MALFEGOR
};
