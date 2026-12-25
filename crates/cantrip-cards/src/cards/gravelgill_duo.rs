use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a black spell, this creature gains fear until end of turn." (CR 702.36, 611.2a): a change to this creature until
/// end of turn, granted through `this_gains_until_end_of_turn`.
fn this_gains_fear(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::Fear)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            effects::this_gets::<1, 1>,
            "Whenever you cast a blue spell, this creature gets +1/+1 until end of turn.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Black as u8 }>),
            this_gains_fear,
            "Whenever you cast a black spell, this creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)",
        ),
    ],
    ..oracle::GRAVELGILL_DUO
};
