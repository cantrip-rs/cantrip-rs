use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures your opponents control with counters on them": a creature whose controller is an opponent of this creature's
/// controller, with a counter of any kind on it (ruling 2008-05-01).
fn is_an_opponents_with_a_counter(q: &dyn Query, controller: PlayerId, creature: ObjectId) -> bool {
    q.controller(creature) != controller && q.obj(creature).counter_array().iter().any(|&n| n != 0)
}

/// "... can't attack" (CR 508.1c), whoever or whatever it would attack.
fn they_cant_attack(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    !is_an_opponents_with_a_counter(q, asker.controller, creature)
}

/// "... or block" (CR 509.1b), whatever is attacking.
fn they_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !is_an_opponents_with_a_counter(q, q.controller(source), blocker)
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[they_cant_attack],
    block_rules: &[they_cant_block],
    ..oracle::KULRATH_KNIGHT
};
