use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each creature you control can't be blocked by more than one creature" (CR 509.1b, 113.1a): a rule of Yuan Shao's, not an
/// ability the creatures gain, asked of each attacker with Yuan Shao as the source.
fn creatures_you_control_one_blocker_at_most(q: &dyn Query, source: ObjectId, attacker: ObjectId) -> Option<usize> {
    (q.controller(attacker) == q.controller(source)).then_some(1)
}

pub static CARD: CardDef = CardDef {
    blocker_limits: &[creatures_you_control_one_blocker_at_most],
    ..oracle::YUAN_SHAO_THE_INDECISIVE
};
