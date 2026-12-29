use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ 1 << Color::Black as u8 }, 5>(
        "As long as your devotion to black is less than five, Erebos isn't a creature.",
    )],
    abilities: &[
        triggered(
            triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES,
            |g, item| effects::may_pay_to_draw(g, item, life(2)),
            "Whenever another creature you control dies, you may pay 2 life. If you do, draw a card.",
        ),
        ability(
            cost("{1}{B}").and(sacrifice(1, targets::filters::another_creature)),
            effects::target_creature_gets::<-2, -1>,
            "{1}{B}, Sacrifice another creature: Target creature gets -2/-1 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::EREBOS_BLEAK_HEARTED
};
