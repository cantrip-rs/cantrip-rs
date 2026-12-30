use cantrip_api::*;
use cantrip_mechanics::{effects, targets, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Delirium — Sacrifice another creature: This creature gets +2/+1 until end of turn. Activate only if there are four or more card
        // types among cards in your graveyard." (CR 602.2, 611.2a): the sacrificed creature is another one, chosen for the cost.
        ability(
            sacrifice(1, targets::filters::another_creature),
            effects::this_gets::<2, 1>,
            "Delirium \u{2014} Sacrifice another creature: This creature gets +2/+1 until end of turn. Activate only if there are four or more card types among cards in your graveyard.",
        )
        .condition(you_have_delirium),
    ],
    ..oracle::REAPER_OF_FLIGHT_MOONSILVER
};
