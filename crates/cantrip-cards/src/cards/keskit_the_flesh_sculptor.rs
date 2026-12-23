use cantrip_api::*;
use cantrip_mechanics::{library, targets::filters};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice three other artifacts and/or creatures: Look at the top three cards of your library. Put two of them into your
/// hand and the other into your graveyard." The sacrifice is a cost (CR 118.3, 701.21), so the three are gone before the look, and
/// the source itself cannot be one of them ("other").
fn look_at_top_three_take_two_rest_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_take_some_rest_to_graveyard(g, item.controller, item.object, 3, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(sacrifice(3, filters::another_creature_or_artifact)),
        look_at_top_three_take_two_rest_to_graveyard,
        "{T}, Sacrifice three other artifacts and/or creatures: Look at the top three cards of your library. Put two of them into your hand and the other into your graveyard.",
    )],
    ..oracle::KESKIT_THE_FLESH_SCULPTOR
};
