use cantrip_api::*;
use cantrip_mechanics::library::look_at_top_take_some_rest_to_graveyard;
use cantrip_oracle as oracle;

/// "Look at the top seven cards of your library. Put two of them into your hand and the rest into your graveyard" (CR 701.20e,
/// 400.3): `look_at_top_take_some_rest_to_graveyard`.
fn look_at_seven_take_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top_take_some_rest_to_graveyard(g, item.controller, item.object, 7, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], look_at_seven_take_two),
    ..oracle::ANCESTRAL_MEMORIES
};
