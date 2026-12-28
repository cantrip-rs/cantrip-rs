use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<3, 3>),
    abilities: &[
        triggers::cycling(mana("{5}{R}{G}{W}"), "Cycling {5}{R}{G}{W} ({5}{R}{G}{W}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::target_creature_gets::<6, 6>,
            "When you cycle this card, target creature gets +6/+6 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::RESOUNDING_ROAR
};
