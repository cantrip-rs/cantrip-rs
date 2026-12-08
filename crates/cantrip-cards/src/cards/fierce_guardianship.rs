use cantrip_api::*;
use cantrip_mechanics::{commander, effects, targets};
use cantrip_oracle as oracle;

/// "If you control a commander, you may cast this spell without paying its mana cost." (CR 118.9, 601.2b): an alternative
/// cost naming no zone. "Counter target noncreature spell." (CR 701.6a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_SPELL], effects::counter_first_target),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost")
        .condition(commander::you_control_a_commander)],
    ..oracle::FIERCE_GUARDIANSHIP
};
