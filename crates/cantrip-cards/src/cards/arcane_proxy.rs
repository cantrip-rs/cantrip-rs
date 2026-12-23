use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers::{if_you_cast_it, THIS_ENTERS}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            copy::exile_first_target_and_may_cast_a_copy_without_paying,
            "When this creature enters, if you cast it, exile target instant or sorcery card with mana value less than or equal to this creature's power from your graveyard. Copy that card. You may cast the copy without paying its mana cost.",
        )
        .condition(if_you_cast_it)
        .targets(&[target(targets::instant_or_sorcery_card_in_your_graveyard_up_to_source_power)]),
    ],
    ..oracle::ARCANE_PROXY
};
