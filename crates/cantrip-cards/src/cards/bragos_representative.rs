use cantrip_api::*;
use cantrip_oracle as oracle;

/// "While voting, you get an additional vote" is `PlayRule::MultipleVotes`, for any vote while it is on the battlefield.
pub static CARD: CardDef = CardDef { play_rules: &[PlayRule::MultipleVotes(1)], ..oracle::BRAGOS_REPRESENTATIVE };
