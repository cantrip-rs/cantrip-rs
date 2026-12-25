use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            effects::first_target_gains_flying,
            "Whenever you cast a blue spell, target creature gains flying until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            effects::damage_each_creature_without_flying::<1>,
            "Whenever you cast a red spell, Tibor and Lumia deals 1 damage to each creature without flying.",
        ),
    ],
    ..oracle::TIBOR_AND_LUMIA
};
