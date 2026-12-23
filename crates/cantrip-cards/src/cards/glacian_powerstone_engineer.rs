use cantrip_api::*;
use cantrip_mechanics::{library, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "Look at the top X cards of your library. Put one of those cards into your hand and the rest into your graveyard." X is the
/// number of artifacts tapped to pay the cost, announced as the ability was activated (CR 107.3a, 601.2b by way of 602.2b);
/// with X of 0 there is nothing to look at (CR 701.20e).
fn look_at_top_x_take_one_rest_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, item.x as usize)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(tap_x_untapped(untapped_artifact_you_control)),
        look_at_top_x_take_one_rest_to_graveyard,
        "{T}, Tap X untapped artifacts you control: Look at the top X cards of your library. Put one of those cards into your hand and the rest into your graveyard.",
    )],
    ..oracle::GLACIAN_POWERSTONE_ENGINEER
};
