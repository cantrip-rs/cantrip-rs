use cantrip_api::*;
use cantrip_mechanics::attach::equipped_creature_cant_be_blocked;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Enchanted creature can't be blocked." (CR 509.1b): `attach::equipped_creature_cant_be_blocked` read for an Aura, a rule of
/// the Aura's attachment and no ability the creature gains.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    block_rules: &[equipped_creature_cant_be_blocked],
    ..oracle::CLOAK_OF_MISTS
};
