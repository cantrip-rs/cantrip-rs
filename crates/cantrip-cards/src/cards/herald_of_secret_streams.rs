use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures you control with +1/+1 counters on them can't be blocked." (CR 509.1b, 122.1): a rule of the Herald's, not an
/// ability the creatures gain (CR 113.1a), so a creature that loses its abilities is still under it. Asked of an attacker its
/// controller controls as blockers are declared: one +1/+1 counter, of that kind only, is enough. A counter put on it after
/// it has become blocked does not unblock it (the ruling), since this is only asked when blocks are declared.
fn countered_creatures_cant_be_blocked(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    q.controller(attacker) != q.controller(source) || q.obj(attacker).counters(CounterKind::PlusOne) == 0
}

pub static CARD: CardDef = CardDef { block_rules: &[countered_creatures_cant_be_blocked], ..oracle::HERALD_OF_SECRET_STREAMS };
