use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::one_or_more_of_subtype_you_control_attack_a_player::<{ lands::sub(Subtype::Halfling) }>),
        tokens::create_a_food_token,
        "Whenever one or more Halflings you control attack a player, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::MERIADOC_BRANDYBUCK
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
