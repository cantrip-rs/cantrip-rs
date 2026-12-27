use cantrip_api::*;
use cantrip_mechanics::replacements::{CREATURE_EXILED_INSTEAD_OF_DYING, damage_target_exiling_what_would_die};
use cantrip_mechanics::{devoid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::ANY], |g, item| {
        damage_target_exiling_what_would_die(g, item, 0, 3);
        Ok(())
    }),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    ..oracle::TOUCH_OF_THE_VOID
};
