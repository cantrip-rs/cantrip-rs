use cantrip_api::*;
use cantrip_mechanics::{choose, copy, library, select, triggers};
use cantrip_oracle as oracle;

/// "Choose a player at random. That player exiles an instant or sorcery card from their graveyard. Copy that card. You may cast the copy
/// without paying its mana cost" (CR 608.2d, 707.12, 608.2g): the chosen player picks the card and its controller casts the copy. A player
/// without such a card exiles nothing, and no other player is chosen in their place (the ruling).
fn copy_a_random_players_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().seats().filter(|&p| g.state().in_game(p)).collect();
    let Some(player) = library::random_of(g, &players) else { return Ok(()) };
    let is_one = |&card: &ObjectId| {
        let chars = g.chars(card);
        chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
    };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(player).filter(is_one).collect();
    let chosen = choose::select(g, player, item.object, Purpose::Exile, cards, select::instant_or_sorcery_cards(select::exactly(1)))?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    let exiled = g.exile(card);
    copy::may_cast_a_copy_without_paying(g, item.controller, exiled)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_YOUR_UPKEEP,
        copy_a_random_players_card,
        "When this creature enters and at the beginning of your upkeep, choose a player at random. That player exiles an instant or sorcery card from their graveyard. Copy that card. You may cast the copy without paying its mana cost.",
    )],
    ..oracle::WILDFIRE_DEVILS
};
