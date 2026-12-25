use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// One trigger for the spell, however many colors it has besides white and black (CR 105.2, 603.2), and one sentence for this
/// creature: base power and toughness 4/4 (CR 613.4b) and flying (CR 702.9b), both until end of turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_both_colors::<{ Color::White as u8 }, { Color::Black as u8 }>),
        effects::this_base_pt_and_gains_until_end_of_turn::<4, 4, { Keywords::of(&[Keyword::Flying]).0 }>,
        "Whenever you cast a spell that's both white and black, this creature has base power and toughness 4/4 until end of turn and gains flying until end of turn.",
    )],
    ..oracle::NIGHTSKY_MIMIC
};
