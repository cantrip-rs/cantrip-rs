use cantrip_api::*;
use cantrip_mechanics::{effects, emerge, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{5}{C}{U}"), targets::filters::creature, "Emerge {5}{C}{U}")],
    abilities: &[triggered(
        CAST_THIS_SPELL,
        effects::tap_and_stun_each_target,
        "When you cast this spell, tap up to two target permanents. Put a stun counter on each of them.",
    )
    .targets(&[targets::PERMANENT.between(0, 2)])],
    ..oracle::TWISTED_RIDDLEKEEPER
};
