use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, effects::exile_targets, "When Chancellor Gorkon dies, exile up to two target creatures.")
            .targets(&[targets::CREATURE.between(0, 2)]),
    ],
    ..oracle::CHANCELLOR_GORKON
};
