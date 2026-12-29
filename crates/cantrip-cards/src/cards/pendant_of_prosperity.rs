use cantrip_api::*;
use cantrip_mechanics::{choose, hand};
use cantrip_oracle as oracle;

/// "[Player] draws a card, then that player may put a land card from their hand onto the battlefield" (CR 121.1, 608.2c, 305.4): a card
/// just drawn may be the land, and putting it is not playing it.
fn draw_then_may_put_a_land(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Result<(), Suspend> {
    g.draw(player, 1);
    g.end_sentence();
    hand::may_put_onto_battlefield(g, player, item.object, |chars| chars.is(CardType::Land))?;
    Ok(())
}

/// The ability's controller first, then the artifact's owner (CR 108.3), who may be the same player.
fn you_then_its_owner(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw_then_may_put_a_land(g, item, item.controller)?;
    g.end_sentence();
    let owner = g.obj(item.object).owner;
    draw_then_may_put_a_land(g, item, owner)
}

pub static CARD: CardDef = CardDef {
    enters_under: Some(choose::enters_under_an_opponent),
    abilities: &[ability(
        cost("{2}, {T}"),
        you_then_its_owner,
        "{2}, {T}: Draw a card, then you may put a land card from your hand onto the battlefield. This artifact's owner draws a card, then that player may put a land card from their hand onto the battlefield.",
    )],
    ..oracle::PENDANT_OF_PROSPERITY
};
