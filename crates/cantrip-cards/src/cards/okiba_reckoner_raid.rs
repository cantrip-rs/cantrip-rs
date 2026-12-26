use cantrip_api::*;
use cantrip_mechanics::statics::{have_menace, your_of_subtype};
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, lands};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    // Each Vehicle under your control, a creature or not (CR 109.2, 301.7).
    statics: &[static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Vehicle) }>, have_menace, "Vehicles you control have menace.")],
    ..oracle::NEZUMI_ROAD_CAPTAIN
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::each_opponent_loses_1_life_you_gain_1, "I, II \u{2014} Each opponent loses 1 life and you gain 1 life."),
        chapter(2, effects::each_opponent_loses_1_life_you_gain_1, "I, II \u{2014} Each opponent loses 1 life and you gain 1 life."),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::OKIBA_RECKONER_RAID
};
