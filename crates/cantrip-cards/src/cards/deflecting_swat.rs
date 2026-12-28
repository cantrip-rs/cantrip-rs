use cantrip_api::*;
use cantrip_mechanics::{commander, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_OR_ABILITY], effects::choose_new_targets_for_first_target),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost").condition(commander::you_control_a_commander)],
    ..oracle::DEFLECTING_SWAT
};
