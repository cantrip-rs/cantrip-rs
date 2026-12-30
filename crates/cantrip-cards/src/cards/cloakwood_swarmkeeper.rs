use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Gathered Swarm — Whenever one or more tokens you control enter, put a +1/+1 counter on this creature." The ability word has no
/// rules meaning (CR 207.2c). "One or more" is one trigger for a batch of tokens entering together (CR 603.2c): `once_per_batch`, as
/// on Caretaker's Talent, so two tokens made by one effect such as Within Range's two Warriors give one counter, not two. The tokens
/// must be yours (`token_you_control_enters`); an opponent's tokens do not count.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::token_you_control_enters),
        effects::plus_one_counter_on_this,
        "Gathered Swarm — Whenever one or more tokens you control enter, put a +1/+1 counter on this creature.",
    )
    .once_per_batch()],
    ..oracle::CLOAKWOOD_SWARMKEEPER
};
