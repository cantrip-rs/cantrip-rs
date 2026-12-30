use cantrip_api::*;
use cantrip_mechanics::replacements::{CREATURE_EXILED_INSTEAD_OF_DYING, damage_target_exiling_what_would_die};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Pillar of Flame deals 2 damage to any target. If a creature dealt damage this way would die this turn, exile it instead."
/// The replacement is the spell's own effect (CR 611.2c, 614.1a) on the creature actually dealt damage by it (CR 120.3): none
/// when the damage was prevented, and the one a redirection sent it to (CR 614.9). It covers any way the creature would die,
/// not only lethal damage (CR 700.4), and it must be a creature when it would die.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], |g, item| {
        damage_target_exiling_what_would_die(g, item, 0, 2);
        Ok(())
    }),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    ..oracle::PILLAR_OF_FLAME
};
