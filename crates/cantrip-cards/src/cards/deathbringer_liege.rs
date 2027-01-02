use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "You may destroy target creature if it's tapped" (CR 608.2c-d, 701.8): any creature may be the target; whether it is tapped is asked
/// as this resolves, and nothing is asked of you when it isn't.
fn may_destroy_it_if_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match targets::object(g, item, 0) {
        Some(creature) if g.obj(creature).tapped => effects::may_destroy_first_target(g, item),
        _ => Ok(()),
    }
}

/// A creature that is both white and black gets both bonuses, and a spell that is both sets off both abilities.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::White as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other white creatures you control get +1/+1.",
        ),
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Black as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other black creatures you control get +1/+1.",
        ),
    ],
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::White as u8 }>),
            effects::may_tap_first_target,
            "Whenever you cast a white spell, you may tap target creature.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Black as u8 }>),
            may_destroy_it_if_tapped,
            "Whenever you cast a black spell, you may destroy target creature if it's tapped.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::DEATHBRINGER_LIEGE
};
