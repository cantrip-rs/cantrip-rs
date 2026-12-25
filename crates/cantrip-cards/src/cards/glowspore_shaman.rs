use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Mill three cards. You may put a land card from your graveyard on top of your library" (CR 701.17a, 608.2c): the land is chosen
/// from every land card in your graveyard after the mill, milled ones included.
fn mill_three_then_may_put_a_land_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 3);
    library::put_a_card_from_your_graveyard_on_top(g, item, select::LAND_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        mill_three_then_may_put_a_land_on_top,
        "When this creature enters, mill three cards. You may put a land card from your graveyard on top of your library.",
    )],
    ..oracle::GLOWSPORE_SHAMAN
};
