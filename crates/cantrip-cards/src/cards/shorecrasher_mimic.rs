use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// One trigger for the spell, however many colors it has besides green and blue (CR 105.2, 603.2), and one sentence for this
/// creature: base power and toughness 5/3 (CR 613.4b) and trample (CR 702.19b), both until end of turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_both_colors::<{ Color::Green as u8 }, { Color::Blue as u8 }>),
        effects::this_base_pt_and_gains_until_end_of_turn::<5, 3, { Keywords::of(&[Keyword::Trample]).0 }>,
        "Whenever you cast a spell that's both green and blue, this creature has base power and toughness 5/3 until end of turn and gains trample until end of turn.",
    )],
    ..oracle::SHORECRASHER_MIMIC
};
