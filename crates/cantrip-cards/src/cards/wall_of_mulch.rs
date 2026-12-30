use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering::of_subtype};
use cantrip_oracle as oracle;

/// "{G}, Sacrifice a Wall: Draw a card." (CR 602.2, 118.3): the sacrifice is a cost, so the Wall is gone before the card is drawn; any Wall
/// the controller controls will do, this one among them.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(sacrifice(1, of_subtype::<{ lands::sub(Subtype::Wall) }>)),
        effects::draw_a_card,
        "{G}, Sacrifice a Wall: Draw a card.",
    )],
    ..oracle::WALL_OF_MULCH
};
