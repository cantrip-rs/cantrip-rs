use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw a card. You may put a land card from your hand onto the battlefield." (CR 121.1, 608.2d): the card drawn may be the land, and
/// putting it onto the battlefield is not playing it (CR 305.4).
fn draw_then_may_put_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.end_sentence();
    effects::may_put_a_land_from_hand(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}{U}"),
        draw_then_may_put_a_land,
        "{2}{G}{U}: Draw a card. You may put a land card from your hand onto the battlefield.",
    )],
    ..oracle::GRETCHEN_TITCHWILLOW
};
