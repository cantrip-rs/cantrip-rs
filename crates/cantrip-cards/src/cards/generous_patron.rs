use cantrip_api::*;
use cantrip_mechanics::{effects, support, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, support 2" (CR 701.41a): up to two other target creatures. "Whenever you put one or more
/// counters on a creature you don't control, draw a card" once for each creature of a batch (CR 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, support::support, "When this creature enters, support 2.")
            .targets(&[targets::OTHER_CREATURE.between(0, 2)]),
        triggered(
            triggers::YOU_PUT_COUNTERS_ON_A_CREATURE_YOU_DONT_CONTROL,
            |g, item| effects::draw(g, item, 1),
            "Whenever you put one or more counters on a creature you don't control, draw a card.",
        )
        .once_per_batch()
        .batch_by_data(),
    ],
    ..oracle::GENEROUS_PATRON
};
