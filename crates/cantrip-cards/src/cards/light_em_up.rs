use cantrip_api::*;
use cantrip_mechanics::{casualty, effects, targets};
use cantrip_oracle as oracle;

/// "Light 'Em Up deals 2 damage to target creature or planeswalker." Casualty 2 copies the spell and the copy may choose a new target
/// (CR 702.153a, 707.10). The target must still be legal on resolution, so the shared damage helper does nothing to an illegal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::damage_first_target::<2>),
    optional_cost: Some(casualty::optional::<2>()),
    labels: &["Cast without casualty", "Casualty 2: sacrifice a creature with power 2 or greater"],
    abilities: &[casualty::trigger("Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell and you may choose a new target for the copy.)")],
    ..oracle::LIGHT_EM_UP
};
