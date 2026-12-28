use cantrip_api::*;
use cantrip_mechanics::replacements::{EXILE_INSTEAD_OF_DYING, damage_target_exiling_what_would_die};
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Spikefield Hazard deals 1 damage to any target. If a permanent dealt damage this way would die this turn, exile it
/// instead." (CR 120.3, 614.1a, 700.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target_exiling_what_would_die(g, item, 0, 1);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::R), "{T}: Add {R}.")],
    ..oracle::SPIKEFIELD_CAVE
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If a permanent dealt damage this way would die this turn, exile it instead.")],
    back: Some(&BACK),
    ..oracle::SPIKEFIELD_HAZARD
};
