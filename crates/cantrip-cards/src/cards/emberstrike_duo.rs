use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Black as u8 }>),
            effects::this_gets::<1, 1>,
            "Whenever you cast a black spell, this creature gets +1/+1 until end of turn.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            effects::this_gains_first_strike,
            "Whenever you cast a red spell, this creature gains first strike until end of turn.",
        ),
    ],
    ..oracle::EMBERSTRIKE_DUO
};
