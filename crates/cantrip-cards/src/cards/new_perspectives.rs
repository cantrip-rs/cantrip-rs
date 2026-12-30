use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "As long as you have seven or more cards in hand, you may pay {0} rather than pay cycling costs." (CR 118.9, 702.29a): the cost
/// of each cycling ability its controller activates, typecycling's too (CR 702.29e), while the hand is that large - the card being
/// cycled still in it as the cost is chosen (the ruling). Only the cost to cycle is replaced: the card is discarded all the same.
fn free_cycling(q: &dyn Query, asker: &Asker, activator: PlayerId, _: ObjectId, def: &ActivatedDef) -> Option<ManaCost> {
    let hand = || q.hand_of(activator).len();
    (def.cycling && activator == asker.controller && hand() >= 7).then_some(ManaCost::ZERO)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::draw(g, item, 3),
        "When this enchantment enters, draw three cards.",
    )],
    ability_alternatives: &[free_cycling],
    ..oracle::NEW_PERSPECTIVES
};
