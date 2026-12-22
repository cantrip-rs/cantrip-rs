use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This creature can't be blocked by creatures the monarch controls" (CR 509.1b): the blocker's controller, read as blockers
/// are declared, is not a player who is the monarch. Blockers are creatures already, and only blocks of this creature count.
fn creatures_the_monarch_controls_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    attacker != source || !q.state().player(q.controller(blocker)).monarch
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch.")],
    block_rules: &[creatures_the_monarch_controls_cant_block],
    ..oracle::AZURE_FLEET_ADMIRAL
};
