use cantrip_api::*;
use cantrip_mechanics::replacements::CREATURE_EXILED_INSTEAD_OF_DYING;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::ANY], |g, item| effects::damage_any_target_exile_a_creature_that_would_die(g, item, 3)),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    ..oracle::TOUCH_OF_THE_VOID
};
