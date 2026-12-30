use cantrip_api::*;
use cantrip_mechanics::{choose, copy, library, select, triggers};
use cantrip_oracle as oracle;

/// "Each player mills three cards. You may exile a creature card from among the cards milled this way. If you do, this creature becomes
/// a copy of that card, except it has this ability" (CR 701.17a, 701.17c, 707.9a): any player's card, for good (CR 611.2a).
fn mill_then_may_become_a_milled_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = library::each_player_mills(g, 3).cards;
    let Some(&card) = choose::select(g, item.controller, item.object, Purpose::Exile, milled, select::CREATURE_CARD)?.first() else { return Ok(()) };
    let exiled = g.exile(card);
    copy::this_becomes_a_copy_of(g, item, exiled, |copied| copied.with_ability(item.ability), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        mill_then_may_become_a_milled_creature,
        "At the beginning of your upkeep, each player mills three cards. You may exile a creature card from among the cards milled this way. If you do, this creature becomes a copy of that card, except it has this ability.",
    )],
    ..oracle::SHADOW_KIN
};
