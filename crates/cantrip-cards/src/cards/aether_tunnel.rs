use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+0 and can't be blocked": the can't-be-blocked half is a rule of the Aura's about the creature
/// (CR 509.1b), no ability the creature has (CR 113.1a).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 0>, "Enchanted creature gets +1/+0.")],
    block_rules: &[attach::equipped_creature_cant_be_blocked],
    ..oracle::AETHER_TUNNEL
};
