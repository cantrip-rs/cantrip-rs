use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{3}{G}{U}: You gain 2 life and draw a card" (CR 119.3, 121.1, 602.2): the activated ability of the Hoopoe, the cost paid by its
/// controller. Flying comes from the card's keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}{U}"),
        effects::gain_life_then_draw::<2, 1>,
        "{3}{G}{U}: You gain 2 life and draw a card.",
    )],
    ..oracle::RIVER_HOOPOE
};
