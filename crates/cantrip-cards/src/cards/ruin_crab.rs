use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::LANDFALL;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Landfall (an ability word, CR 207.2c): "Whenever a land you control enters, each opponent mills three cards." Every
    // opponent mills at once, as one event (CR 701.17a, 101.4).
    abilities: &[triggered(
        LANDFALL,
        effects::each_opponent_mills::<3>,
        "Landfall \u{2014} Whenever a land you control enters, each opponent mills three cards.",
    )],
    ..oracle::RUIN_CRAB
};
