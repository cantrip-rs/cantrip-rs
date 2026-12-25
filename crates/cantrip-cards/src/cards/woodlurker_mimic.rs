use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// One trigger for the spell, however many colors it has besides black and green (CR 105.2, 603.2), and one sentence for this
/// creature: base power and toughness 4/5 (CR 613.4b) and wither (CR 702.80a), both until end of turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_both_colors::<{ Color::Black as u8 }, { Color::Green as u8 }>),
        effects::this_base_pt_and_gains_until_end_of_turn::<4, 5, { Keywords::of(&[Keyword::Wither]).0 }>,
        "Whenever you cast a spell that's both black and green, this creature has base power and toughness 4/5 until end of turn and gains wither until end of turn.",
    )],
    ..oracle::WOODLURKER_MIMIC
};
