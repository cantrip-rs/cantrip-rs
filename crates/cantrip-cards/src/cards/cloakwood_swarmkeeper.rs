use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::token_you_control_enters};
use cantrip_oracle as oracle;

/// "Gathered Swarm — Whenever one or more tokens you control enter, put a +1/+1 counter on this creature." (CR 207.2c, 603.2c,
/// 603.6a): once for all the tokens that entered together.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, token_you_control_enters),
        effects::plus_one_counter_on_this,
        "Gathered Swarm \u{2014} Whenever one or more tokens you control enter, put a +1/+1 counter on this creature.",
    )
    .once_per_batch()],
    ..oracle::CLOAKWOOD_SWARMKEEPER
};
