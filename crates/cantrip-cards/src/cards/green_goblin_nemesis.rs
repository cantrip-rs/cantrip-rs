use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DISCARD_A_NONLAND_CARD,
            effects::plus_one_counters_on_target::<1>,
            "Whenever you discard a nonland card, put a +1/+1 counter on target Goblin you control.",
        )
        .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Goblin) }>)]),
        triggered(
            triggers::YOU_DISCARD_A_LAND_CARD,
            tokens::create_a_tapped_treasure,
            "Whenever you discard a land card, create a tapped Treasure token.",
        ),
    ],
    ..oracle::GREEN_GOBLIN_NEMESIS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
