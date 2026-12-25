use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "X is the number of cards put into their graveyard from anywhere this turn" (CR 400.7, 111.7): every card, not a token, that a
/// move into the enchanted player's graveyard made this turn, counted once each, whether or not it is still there.
fn cards_put_into_their_graveyard_this_turn(g: &dyn Game, player: PlayerId) -> u32 {
    g.history()
        .select(EventQuery::kind(EventMask::ZONE_CHANGE).to(ZoneKind::Graveyard).this_turn())
        .filter(|r| matches!(r.event, Event::ZoneChange { new, to, .. } if to == Zone::graveyard(player) && !g.obj(new).token))
        .count() as u32
}

/// "At the beginning of each end step, enchanted player mills X cards" (CR 603.2, 701.17a): X is counted as the ability resolves
/// (CR 608.2h), from the cards put into the enchanted player's graveyard this turn, and they mill from their own library.
fn mill_as_many_as_cards_put_into_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(enchanted) = g.obj(item.object).attached_player else { return Ok(()) };
    let x = cards_put_into_their_graveyard_this_turn(g, enchanted);
    g.mill(enchanted, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        mill_as_many_as_cards_put_into_their_graveyard,
        "At the beginning of each end step, enchanted player mills X cards, where X is the number of cards put into their graveyard from anywhere this turn.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::FRAYING_SANITY
};
