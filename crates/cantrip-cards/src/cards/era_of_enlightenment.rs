use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::scry_two, "I \u{2014} Scry 2."),
        chapter(2, effects::gain_life_amount::<2>, "II \u{2014} You gain 2 life."),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    ..oracle::ERA_OF_ENLIGHTENMENT
};
