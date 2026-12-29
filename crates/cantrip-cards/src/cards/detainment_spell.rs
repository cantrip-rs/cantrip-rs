use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature's activated abilities can't be activated" (CR 602.5, 605.1a): a rule of the Aura's, mana abilities among
/// them. Attaching to a creature it can't enchant, or the one it is on, does nothing (CR 701.3b).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(cost("{1}{W}"), attach::attach_to_target, "{1}{W}: Attach this Aura to target creature.").targets(&[targets::CREATURE])],
    activation_rules: &[attach::enchanted_permanent_cant_activate],
    ..oracle::DETAINMENT_SPELL
};
