use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::have_vigilance, "Creatures you control have vigilance.")],
    abilities: &[
        ability(loyalty(1), effects::gain_life_amount::<3>, "+1: You gain 3 life."),
        ability(
            loyalty(-2),
            effects::counters_on_your_creatures_and_other_planeswalkers::<1>,
            "\u{2212}2: Put a +1/+1 counter on each creature you control and a loyalty counter on each other planeswalker you control.",
        ),
    ],
    ..oracle::AJANI_THE_GREATHEARTED
};
