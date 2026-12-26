use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], |g, item| effects::damage_any_target_no_regen_and_exile_creature_if_it_dies(g, item, item.x)),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If it's a creature, it can't be regenerated this turn, and if it would die this turn, exile it instead.")],
    ..oracle::DISINTEGRATE
};
