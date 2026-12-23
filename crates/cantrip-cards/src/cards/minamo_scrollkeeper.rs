use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Your maximum hand size is increased by one" (CR 402.2, 613.11). Defender is printed.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::MaximumHandSizeIncreased(1)],
    ..oracle::MINAMO_SCROLLKEEPER
};
