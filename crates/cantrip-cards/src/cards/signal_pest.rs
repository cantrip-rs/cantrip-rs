use cantrip_api::*;
use cantrip_mechanics::battle_cry;
use cantrip_oracle as oracle;

/// "This creature can't be blocked except by creatures with flying or reach." (CR 509.1b)
fn only_flying_or_reach_may_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    let keywords = q.chars(blocker).keywords;
    source != attacker || keywords.has(Keyword::Flying) || keywords.has(Keyword::Reach)
}

pub static CARD: CardDef = CardDef { abilities: &[battle_cry::TRIGGER], block_rules: &[only_flying_or_reach_may_block], ..oracle::SIGNAL_PEST };
