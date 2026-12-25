use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of enchanted player's upkeep, that player exiles two cards from their graveyard." (CR 503.1a, 701.13a): the
/// enchanted player chooses which two (CR 608.2d), or all of a smaller graveyard goes (CR 609.3).
fn that_player_exiles_two_cards_from_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let graveyard = g.state().graveyard_cards(player).collect();
    let chosen = choose::select(g, player, item.object, Purpose::Exile, graveyard, select::cards(select::as_many_as_can(2)))?;
    g.exile_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        that_player_exiles_two_cards_from_their_graveyard,
        "At the beginning of enchanted player's upkeep, that player exiles two cards from their graveyard.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_OBLIVION
};
