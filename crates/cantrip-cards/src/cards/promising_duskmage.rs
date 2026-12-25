use cantrip_api::*;
use cantrip_mechanics::{effects, this_has_a_plus_one_counter, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "When this creature dies, if it had a +1/+1 counter on it, draw a card." (CR 603.4)
    abilities: &[triggered(THIS_DIES, |g, item| effects::draw(g, item, 1), "When this creature dies, if it had a +1/+1 counter on it, draw a card.")
        .condition(this_has_a_plus_one_counter)],
    ..oracle::PROMISING_DUSKMAGE
};
