use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature can't be blocked except by creatures with flying" (CR 509.1b, 604.1): a rule of its own about who may block it.
/// Reach is not flying (the ruling). Hexproof is a core keyword.
fn only_flying_may_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    attacker != source || q.chars(blocker).keywords.has(Keyword::Flying)
}

pub static CARD: CardDef = CardDef { block_rules: &[only_flying_may_block], ..oracle::SILHANA_LEDGEWALKER };
