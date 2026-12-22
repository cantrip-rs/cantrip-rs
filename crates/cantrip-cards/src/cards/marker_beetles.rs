use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature dies, target creature gets +1/+1 until end of turn." (CR 603.10a, 608.2b, 611.2a)
        triggered(triggers::THIS_DIES, effects::target_creature_gets::<1, 1>, "When this creature dies, target creature gets +1/+1 until end of turn.")
            .targets(&[targets::CREATURE]),
        // "{2}, Sacrifice this creature: Draw a card." (CR 602.2, 701.21): sacrificing it is part of the cost.
        ability(cost("{2}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, Sacrifice this creature: Draw a card."),
    ],
    ..oracle::MARKER_BEETLES
};
