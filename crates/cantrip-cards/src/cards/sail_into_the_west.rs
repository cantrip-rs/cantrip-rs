use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, vote};
use cantrip_oracle as oracle;

/// "If return gets more votes, each player returns up to two cards from their graveyard to their hand, then you exile Sail into
/// the West. If embark gets more votes or the vote is tied, each player may discard their hand and draw seven cards." The cards
/// to return are chosen in turn order from the active player and returned together (the ruling); only the first outcome exiles
/// this spell.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !vote::first_option_wins(g, item, &CARD)? {
        return effects::each_player_may_discard_hand_and_draw_seven(g, item);
    }
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut returning: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &everyone, |g, player| {
        let graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
        returning.extend(choose::select(g, player, item.object, Purpose::PutIntoHand, graveyard, select::cards(select::up_to(2)))?);
        Ok(())
    })?;
    g.return_to_hand(&returning);
    g.end_sentence();
    g.exile_all(&[item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["return", "embark"], ..oracle::SAIL_INTO_THE_WEST };
