use cantrip_api::*;
use cantrip_mechanics::{effects, lands, partner_with, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Shabraz, the Skyshark", "Partner with Shabraz, the Skyshark (When this creature enters, target player may put Shabraz into their hand from their library, then shuffle.)"),
        triggered(
            triggers::YOU_DISCARD,
            effects::plus_one_counter_on_this_and_it_damages_each_opponent,
            "Whenever you discard a card, put a +1/+1 counter on Brallin and it deals 1 damage to each opponent.",
        ),
        ability(
            cost("{R}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>,
            "{R}: Target Shark gains trample until end of turn.",
        )
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Shark) }>)]),
    ],
    ..oracle::BRALLIN_SKYSHARK_RIDER
};
