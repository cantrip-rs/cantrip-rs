use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Creatures with power less than this creature's power can't block creatures you control" (CR 509.1b): of a possible
/// block of an attacker its controller controls, the blocker's power must be at least this creature's, both as they are
/// as blockers are declared (ruling 2020-08-07). A block already made stands.
fn weaker_cant_block_yours(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    q.controller(attacker) != q.controller(source) || q.chars(blocker).power.unwrap_or(0) >= q.chars(source).power.unwrap_or(0)
}

pub static CARD: CardDef = CardDef {
    block_rules: &[weaker_cant_block_yours],
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        effects::plus_one_counter_on_this,
        "Whenever another creature you control enters, put a +1/+1 counter on this creature.",
    )],
    ..oracle::CHAMPION_OF_LAMBHOLT
};
