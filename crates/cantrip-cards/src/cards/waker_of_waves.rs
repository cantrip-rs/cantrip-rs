use cantrip_api::*;
use cantrip_mechanics::library::look_at_top_take_one_rest_to_graveyard;
use cantrip_mechanics::statics::{plus_pt, your_opponents_creatures};
use cantrip_oracle as oracle;

/// "{1}{U}, Discard this card: Look at the top two cards of your library. Put one of them into your hand and the other into your
/// graveyard." (CR 401.2, 701.9a): the card is discarded as a cost, so it is in the graveyard when this resolves.
fn look_at_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 2)
}

/// "Creatures your opponents control get -1/-0." (CR 604.1, 613.4c)
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, your_opponents_creatures, plus_pt::<-1, 0>, "Creatures your opponents control get -1/-0.")],
    abilities: &[ability(
        cost("{1}{U}").and(DISCARD_THIS),
        look_at_two,
        "{1}{U}, Discard this card: Look at the top two cards of your library. Put one of them into your hand and the other into your graveyard.",
    )
    .from(ZoneKind::Hand)],
    ..oracle::WAKER_OF_WAVES
};
