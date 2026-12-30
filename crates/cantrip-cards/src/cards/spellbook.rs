use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You have no maximum hand size" (CR 402.2, 514.1): a play rule for Spellbook's controller alone, so the other player
/// still discards down to seven in their cleanup step. Effects on a maximum hand size apply in timestamp order (CR 613.11;
/// the ruling): a Null Profusion that entered before this leaves no maximum, one that entered after it a maximum of two.
pub static CARD: CardDef = CardDef { play_rules: &[PlayRule::MaximumHandSize(None)], ..oracle::SPELLBOOK };
