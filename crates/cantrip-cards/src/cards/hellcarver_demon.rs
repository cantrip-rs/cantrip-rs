use cantrip_api::*;
use cantrip_mechanics::{choose, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, sacrifice all other permanents you control and discard your hand.
/// Exile the top six cards of your library. You may cast any number of spells from among cards exiled this way without paying
/// their mana costs." The sacrifices, the discard and the exile happen in that order as the trigger resolves (CR 608.2c); the
/// cards exiled are the ones that reached exile (a replacement may send one elsewhere), and the spells among them are cast
/// while this resolves, whatever their timing (CR 608.2g), by `choose::cast_any_number_free`.
fn lose_everything_else_then_cast_from_the_top_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let others: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| id != item.object).collect();
    g.sacrifice(you, &others);
    g.discard_hand(you);
    let top = top_of_library(g, you, 6);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    choose::cast_any_number_free(g, you, item.object, &exiled)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        lose_everything_else_then_cast_from_the_top_six,
        "Whenever this creature deals combat damage to a player, sacrifice all other permanents you control and discard your hand. Exile the top six cards of your library. You may cast any number of spells from among cards exiled this way without paying their mana costs.",
    )],
    ..oracle::HELLCARVER_DEMON
};
