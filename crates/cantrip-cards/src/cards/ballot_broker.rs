use cantrip_api::*;
use cantrip_oracle as oracle;

/// "While voting, you may vote an additional time" (CR 701.38d) is `PlayRule::AdditionalVotes`, for any vote while Ballot
/// Broker is on the battlefield.
pub static CARD: CardDef = CardDef { play_rules: &[PlayRule::AdditionalVotes(1)], ..oracle::BALLOT_BROKER };
