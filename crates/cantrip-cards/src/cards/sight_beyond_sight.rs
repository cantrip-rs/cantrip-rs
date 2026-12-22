use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library."
fn look_at_top_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_two_take_one_other_on_bottom(g, item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], look_at_top_two),
    rebound: true,
    ..oracle::SIGHT_BEYOND_SIGHT
};
