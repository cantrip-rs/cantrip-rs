use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "This creature can't attack unless defending player controls a Swamp." (CR 508.1c): the defending player, not the controller,
/// must control a Swamp. Sea Serpent and Gorilla Pack print the same rule for their own land types.
/// "When you control no Swamps, sacrifice this creature." (CR 603.8): the state trigger, shared with Barbarian Outcast.
pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(lands::you_control_no_land_type::<{ lands::sub(Subtype::Swamp) }>, effects::sacrifice_self,
        "When you control no Swamps, sacrifice this creature.")],
    attack_rules: &[lands::attack_rule_defender_controls::<{ lands::sub(Subtype::Swamp) }>],
    ..oracle::BOG_SERPENT
};
