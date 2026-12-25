use cantrip_api::*;
use cantrip_mechanics::effects::this_base_pt_until_end_of_turn;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// Base power and toughness 5/5 until end of turn (CR 613.4b, 611.2a) is set in layer 7b, so counters and pumps still count.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_KICKED_SPELL,
        this_base_pt_until_end_of_turn::<5, 5>,
        "Whenever you cast a kicked spell, this creature has base power and toughness 5/5 until end of turn.",
    )],
    ..oracle::RISEN_RIPTIDE
};
