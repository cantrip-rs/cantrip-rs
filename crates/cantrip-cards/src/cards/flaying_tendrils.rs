use cantrip_api::*;
use cantrip_mechanics::devoid;
use cantrip_mechanics::effects::all_creatures_get_and_replacement_this_turn;
use cantrip_mechanics::replacements::{creature_would_die_this_turn, exile_instead_apply_granted};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[], all_creatures_get_and_replacement_this_turn::<-2, -2>),
    granted_replacements: &[granted_replacement(ReplacementKind::ZoneChange, creature_would_die_this_turn, exile_instead_apply_granted, "exiled instead of dying")
        .text("If a creature would die this turn, exile it instead.")],
    ..oracle::FLAYING_TENDRILS
};
