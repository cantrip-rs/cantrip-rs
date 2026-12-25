use cantrip_api::*;
use cantrip_mechanics::{choose, replacements};
use cantrip_oracle as oracle;

/// "... each player returns a permanent they control to its owner's hand instead" (CR 101.4): in turn order from the active
/// player, each chooses one of their permanents (nothing is asked of a player with none), and they are returned together.
fn each_returns(g: &mut dyn Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    let _ = each_player_returns_a_permanent(g, asker.source);
    Vec::new()
}

fn each_player_returns_a_permanent(g: &mut dyn Game, source: ObjectId) -> Result<(), Suspend> {
    let mut chosen = Vec::new();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    cantrip_mechanics::players::each_in_turn(g, &players, |g, player| {
        let theirs = g.permanents_of(player);
        chosen.extend(choose::card(g, player, source, Purpose::ReturnToHand, theirs)?);
        Ok(())
    })?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        replacements::make_replacement_this_turn,
        "{1}: The next time you would draw a card this turn, each player returns a permanent they control to its owner's hand instead.",
    )],
    granted_replacements: &[replacements::next_draw_this_turn_instead("instead, each player returns a permanent they control to its owner's hand")
    .then(each_returns)
    .text("The next time you would draw a card this turn, each player returns a permanent they control to its owner's hand instead.")],
    ..oracle::WORDS_OF_WIND
};
