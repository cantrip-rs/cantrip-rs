use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a white spell, this creature gains vigilance until end of turn." (CR 702.20, 611.2a): a change to this creature
/// until end of turn, granted through `this_gains_until_end_of_turn`.
fn this_gains_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::Vigilance)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Green as u8 }>),
            effects::this_gets::<1, 1>,
            "Whenever you cast a green spell, this creature gets +1/+1 until end of turn.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::White as u8 }>),
            this_gains_vigilance,
            "Whenever you cast a white spell, this creature gains vigilance until end of turn.",
        ),
    ],
    ..oracle::SAFEHOLD_DUO
};
