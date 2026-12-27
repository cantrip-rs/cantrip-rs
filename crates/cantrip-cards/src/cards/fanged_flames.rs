use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_DYING;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::damage_target_exile_if_it_would_die::<4>),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If that creature or planeswalker would die this turn, exile it instead.")],
    ..oracle::FANGED_FLAMES
};
