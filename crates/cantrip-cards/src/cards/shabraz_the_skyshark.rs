use cantrip_api::*;
use cantrip_mechanics::{effects, lands, partner_with, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Brallin, Skyshark Rider", "Partner with Brallin, Skyshark Rider"),
        triggered(
            triggers::YOU_DRAW_A_CARD,
            effects::plus_one_counter_on_this_and_gain_a_life,
            "Whenever you draw a card, put a +1/+1 counter on Shabraz and you gain 1 life.",
        ),
        ability(cost("{W/U}"), effects::first_target_gains_flying, "{W/U}: Target Human gains flying until end of turn.")
            .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Human) }>)]),
    ],
    ..oracle::SHABRAZ_THE_SKYSHARK
};
