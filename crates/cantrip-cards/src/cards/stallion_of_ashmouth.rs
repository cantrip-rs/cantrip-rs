use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}"),
        effects::this_gets::<1, 1>,
        "Delirium \u{2014} {1}{B}: This creature gets +1/+1 until end of turn. Activate only if there are four or more card types among cards in your graveyard.",
    )
    .condition(you_have_delirium)],
    ..oracle::STALLION_OF_ASHMOUTH
};
