use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            effects::tap_targets,
            "Whenever you cast a blue spell, tap up to one target creature.",
        )
        .targets(&[targets::CREATURE.optional()]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            |g, item| effects::may_discard_to_draw(g, item, 1),
            "Whenever you cast a red spell, you may discard a card. If you do, draw a card.",
        ),
    ],
    ..oracle::ICEMAN_AND_FIRESTAR
};
