use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more tokens you control enter, put that many +1/+1 counters on this creature" (CR 603.2c, 122.1): one trigger for
/// all the tokens that enter together under this creature's controller, "that many" being how many they were, even if some have left.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::token_you_control_enters),
        effects::that_many_plus_one_counters_on_this,
        "Whenever one or more tokens you control enter, put that many +1/+1 counters on this creature.",
    )
    .once_per_batch()],
    ..oracle::WOODLAND_CHAMPION
};
