use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, you may have it deal 1 damage to any target" (CR 603.10a, 120.3): the controller's choice is made as
/// the trigger resolves, and the creature is the source as it last existed on the battlefield (CR 113.7a, 608.2h). Declining deals
/// nothing; the target was chosen when the trigger was put on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::may_have_this_deal_n_damage_to_target::<1>, "When this creature dies, you may have it deal 1 damage to any target.")
        .targets(&[targets::ANY])],
    ..oracle::GOBLIN_ARSONIST
};
