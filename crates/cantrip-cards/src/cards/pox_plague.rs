use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, half_chosen_to_sacrifice, players};
use cantrip_oracle as oracle;

/// "Each player loses half their life, then discards half the cards in their hand, then sacrifices half the permanents they
/// control of their choice. Round down each time." (CR 608.2c, 101.4, 107.1a) The three steps are done in order, and each
/// half is taken of what the player has when that step begins, so the life lost, the cards discarded and the permanents
/// sacrificed all shrink what the next step halves. A life total of zero or less has no half to lose (CR 107.1b).
///
/// In each step the players act together: they choose in turn order from the active player, each seeing what the players
/// before them chose, and every choice is carried out at once (CR 101.4), so "whenever a creature dies" sees them die
/// together. A player takes half the permanents they control, those that can't be sacrificed counted among them, and
/// sacrifices all of those that can when there are not that many (CR 701.21a, 101.2).
fn pox_plague(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| players::reached(g, p)).collect();
    let losses: Vec<(PlayerId, i32)> = players.iter().map(|&player| (player, g.state().player(player).life.max(0) / 2)).collect();
    g.lose_life_together(&losses);
    let mut discarding = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let half = g.state().zone(Zone::hand(player)).len() as u32 / 2;
        discarding.extend(choose_from_hand(g, player, item.object, half)?);
        Ok(())
    })?;
    g.discard_together(&discarding);
    let mut sacrificing = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let controlled = g.permanents_of(player);
        let chosen = half_chosen_to_sacrifice(g, player, item.object, controlled, false)?;
        sacrificing.extend(chosen.into_iter().map(|id| (player, id)));
        Ok(())
    })?;
    g.sacrifice_each(&sacrificing);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], pox_plague), ..oracle::POX_PLAGUE };
