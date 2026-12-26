use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Carbonize deals 3 damage to any target" (CR 120.3): the same creature rules as Disintegrate, with a fixed amount.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], |g, item| effects::damage_any_target_no_regen_and_exile_creature_if_it_dies(g, item, 3)),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If it's a creature, it can't be regenerated this turn, and if it would die this turn, exile it instead.")],
    ..oracle::CARBONIZE
};
