use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// One trigger for the spell, however many colors it has besides red and white (CR 105.2, 603.2), and one sentence for this
/// creature: base power and toughness 4/2 (CR 613.4b) and first strike (CR 702.7a), both until end of turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_both_colors::<{ Color::Red as u8 }, { Color::White as u8 }>),
        effects::this_base_pt_and_gains_until_end_of_turn::<4, 2, { Keywords::of(&[Keyword::FirstStrike]).0 }>,
        "Whenever you cast a spell that's both red and white, this creature has base power and toughness 4/2 until end of turn and gains first strike until end of turn.",
    )],
    ..oracle::BATTLEGATE_MIMIC
};
