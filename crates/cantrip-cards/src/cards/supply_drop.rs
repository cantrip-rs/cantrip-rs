use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::target_creature_gets::<2, 2>,
            "When this artifact enters, target creature you control gets +2/+2 until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(cost("{4}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{4}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::SUPPLY_DROP
};
