use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}, Discard a card: Creatures you control gain haste until end of turn." (CR 611.2c, 702.10)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(discard_cards(1)),
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
        "{T}, Discard a card: Creatures you control gain haste until end of turn.",
    )],
    ..oracle::VIASHINO_LASHCLAW
};
