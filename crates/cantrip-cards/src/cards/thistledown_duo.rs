use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::White as u8 }>),
            effects::this_gets::<1, 1>,
            "Whenever you cast a white spell, this creature gets +1/+1 until end of turn.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            effects::this_gains_flying,
            "Whenever you cast a blue spell, this creature gains flying until end of turn.",
        ),
    ],
    ..oracle::THISTLEDOWN_DUO
};
