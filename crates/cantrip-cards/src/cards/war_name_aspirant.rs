use cantrip_api::*;
use cantrip_mechanics::raid;
use cantrip_oracle as oracle;

/// "This creature can't be blocked by creatures with power 1 or less" (CR 509.1b) as a `CardDef::block_rules` entry: the blocker's
/// current power, read as blockers are declared; a change of it later undoes no block (the 2014-09-20 ruling).
fn power_one_or_less_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || q.chars(blocker).power.unwrap_or(0) > 1
}

pub static CARD: CardDef = CardDef {
    block_rules: &[power_one_or_less_cant_block],
    enters: Some(raid::enters_with_a_plus_one_counter),
    ..oracle::WAR_NAME_ASPIRANT
};
