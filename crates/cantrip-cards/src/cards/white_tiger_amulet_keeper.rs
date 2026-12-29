use cantrip_api::*;
use cantrip_mechanics::hand;
use cantrip_oracle as oracle;

/// "{3}{G}, Exile this card from your graveyard: Draw a card. You may put a land card from your hand onto the battlefield." (CR 602.1,
/// 608.2c): the draw comes first and is mandatory; the land entry is optional, from the controller's own hand, and is not a land play.
/// The ability works from the graveyard only; the exile is a cost, so the card is gone before the draw.
fn draw_and_may_put_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.end_sentence();
    hand::may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{G}").and(EXILE_THIS), draw_and_may_put_land, "{3}{G}, Exile this card from your graveyard: Draw a card. You may put a land card from your hand onto the battlefield.")
        .from(ZoneKind::Graveyard)],
    ..oracle::WHITE_TIGER_AMULET_KEEPER
};
