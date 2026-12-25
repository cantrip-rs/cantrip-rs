use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This creature can't attack alone." (CR 508.1c): it attacks only as one of two or more attackers, as Pet Sehlat does.
/// "Whenever this creature attacks, untap target creature." (CR 701.26b): any creature, the attacker included, tapped or not;
/// an untapped one is untouched. Untapping an attacking creature does not remove it from combat.
pub static CARD: CardDef = CardDef {
    combat_groups: &[CombatGroupRule { role: CombatRole::Attacker, about: Some(filters::this_permanent), at_least: 2, at_most: u32::MAX }],
    abilities: &[triggered(THIS_ATTACKS, effects::untap_targets, "Whenever this creature attacks, untap target creature.").targets(&[targets::CREATURE])],
    ..oracle::MILITIA_RALLIER
};
