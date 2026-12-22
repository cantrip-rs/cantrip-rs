use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Slivers can't be blocked except by Slivers." (CR 509.1b): a block rule on each Shifting Sliver, which the engine asks of every
/// attacker and blocker on the battlefield, so the rule covers both players' Slivers. A Sliver attacker is blocked only by a Sliver.
fn slivers_cant_be_blocked_except_by_slivers(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    !q.chars(attacker).has_subtype(q.words(source).subtype(Subtype::Sliver))
        || q.chars(blocker).has_subtype(q.words(source).subtype(Subtype::Sliver))
}

pub static CARD: CardDef = CardDef {
    block_rules: &[slivers_cant_be_blocked_except_by_slivers],
    ..oracle::SHIFTING_SLIVER
};
