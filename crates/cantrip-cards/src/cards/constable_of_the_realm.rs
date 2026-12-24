use cantrip_api::*;
use cantrip_mechanics::{exile_target_until_leaves_effect, renown, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        renown::renown::<2>("Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two +1/+1 counters on it and it becomes renowned.)"),
        // Counters put for any reason, not only by its renown (the 2021-06-18 ruling).
        triggered(
            triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS,
            exile_target_until_leaves_effect,
            "Whenever one or more +1/+1 counters are put on this creature, exile up to one other target nonland permanent until this creature leaves the battlefield.",
        )
        .targets(&[up_to_one(targets::other_nonland_permanent_filter)]),
    ],
    ..oracle::CONSTABLE_OF_THE_REALM
};
