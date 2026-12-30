use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature can't be blocked except by creatures with flying." (CR 509.1b): a blocker without flying is refused, the inverse of
/// Gnat Alley Creeper's rule. Hexproof is printed, so the stub's keyword stands.
fn cant_be_blocked_except_by_flying_rule(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    attacker != source || q.chars(blocker).keywords.has(Keyword::Flying)
}

pub static CARD: CardDef = CardDef {
    block_rules: &[cant_be_blocked_except_by_flying_rule],
    ..oracle::SILHANA_LEDGEWALKER
};
