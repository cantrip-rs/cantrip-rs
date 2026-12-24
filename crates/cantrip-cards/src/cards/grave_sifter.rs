use cantrip_api::*;
use cantrip_mechanics::{choose, chosen_type, players, select, triggers};
use cantrip_oracle as oracle;

/// "Each player chooses a creature type and returns any number of cards of that type from their graveyard to their hand" (CR 101.4):
/// in turn order from the active player, each chooses a type and then the cards, knowing what those before them chose; then all the
/// cards chosen return together. A card "of that type" has the type and need not be a creature card: a kindred card has one too
/// (CR 308.2). The type is the one the player chose, so no word of this creature's text changes it.
fn each_player_returns_cards_of_a_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut returning: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &everyone, |g, player| {
        let chosen = chosen_type::creature_type_now(g, player, item.object)?;
        let of_that_type: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&card| g.chars(card).has_subtype(chosen)).collect();
        returning.extend(choose::select(g, player, item.object, Purpose::PutIntoHand, of_that_type, select::cards(select::ANY_NUMBER))?);
        Ok(())
    })?;
    g.return_to_hand(&returning);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_player_returns_cards_of_a_type,
        "When this creature enters, each player chooses a creature type and returns any number of cards of that type from their graveyard to their hand.",
    )],
    ..oracle::GRAVE_SIFTER
};
