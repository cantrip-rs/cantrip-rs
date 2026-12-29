use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DISCARD,
        effects::plus_one_counter_on_target,
        "Whenever you discard a card, put a +1/+1 counter on target Spider you control.",
    )
    .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Spider) }>)])],
    ..oracle::LADY_SPIDER_MAYBELLE_REILLY
};
