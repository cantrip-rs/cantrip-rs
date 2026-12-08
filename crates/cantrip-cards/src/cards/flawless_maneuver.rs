use cantrip_api::*;
use cantrip_mechanics::{commander, effects};
use cantrip_oracle as oracle;

/// "If you control a commander, you may cast this spell without paying its mana cost." (CR 118.9, 601.2b): an alternative
/// cost naming no zone. "Creatures you control gain indestructible until end of turn." (CR 702.12b, 611.2c): the creatures
/// the caster controls as it resolves, and none that enters later.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost")
        .condition(commander::you_control_a_commander)],
    ..oracle::FLAWLESS_MANEUVER
};
