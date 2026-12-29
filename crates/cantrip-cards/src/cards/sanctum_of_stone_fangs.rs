use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_FIRST_MAIN_PHASE,
        effects::each_opponent_loses_life_you_gain_life_for_each_subtype_you_control::<{ lands::sub(Subtype::Shrine) }>,
        "At the beginning of your first main phase, each opponent loses X life and you gain X life, where X is the number of Shrines you control.",
    )],
    ..oracle::SANCTUM_OF_STONE_FANGS
};
