use cantrip_api::*;
use cantrip_mechanics::triggers::LANDFALL;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Landfall (an ability word, CR 207.2c): "Whenever a land you control enters, target player mills three cards." (CR 701.17a)
    abilities: &[triggered(
        LANDFALL,
        effects::target_player_mills::<3>,
        "Landfall \u{2014} Whenever a land you control enters, target player mills three cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::HEDRON_CRAB
};
