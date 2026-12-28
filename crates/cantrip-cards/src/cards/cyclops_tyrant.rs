use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature can't block creatures with power 2 or less" (CR 509.1b) as a `CardDef::block_rules` entry: the attacker's power is
/// read as blocks are declared.
fn this_cant_block_power_2_or_less(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != blocker || q.chars(attacker).power.unwrap_or(0) > 2
}

pub static CARD: CardDef = CardDef { block_rules: &[this_cant_block_power_2_or_less], ..oracle::CYCLOPS_TYRANT };
