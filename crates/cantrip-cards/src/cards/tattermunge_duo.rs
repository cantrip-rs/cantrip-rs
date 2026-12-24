use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a green spell, this creature gains forestwalk until end of turn." (CR 603.2, 702.14, 611.2a). The keyword is
/// a change to this creature until end of turn, so it is granted through `this_gains_until_end_of_turn`.
fn this_gains_forestwalk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::Forestwalk)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            effects::this_gets::<1, 1>,
            "Whenever you cast a red spell, this creature gets +1/+1 until end of turn.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Green as u8 }>),
            this_gains_forestwalk,
            "Whenever you cast a green spell, this creature gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)",
        ),
    ],
    ..oracle::TATTERMUNGE_DUO
};
