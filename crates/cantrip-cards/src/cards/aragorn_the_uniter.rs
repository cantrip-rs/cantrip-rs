use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Human Soldier creature token."
fn make_human_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 1)?;
    Ok(())
}

/// Each ability is its own trigger of one spell cast (CR 603.2c, 601.2i): a spell of several colors triggers each one whose
/// color it has, and its controller orders them (CR 603.3b). The color is the spell's as it stands on the stack, read through
/// the words of this creature's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::White as u8 }>),
            make_human_soldier,
            "Whenever you cast a white spell, create a 1/1 white Human Soldier creature token.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            effects::scry_two,
            "Whenever you cast a blue spell, scry 2.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            effects::damage_first_target::<3>,
            "Whenever you cast a red spell, Aragorn deals 3 damage to target opponent.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Green as u8 }>),
            effects::target_creature_gets::<4, 4>,
            "Whenever you cast a green spell, target creature gets +4/+4 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::ARAGORN_THE_UNITER
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
