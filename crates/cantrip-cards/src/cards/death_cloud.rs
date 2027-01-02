use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player loses X life, discards X cards, sacrifices X creatures of their choice, then sacrifices X lands of their choice"
/// (CR 101.4, 107.3, 119.3, 701.9a, 701.21a): each step is done by every player before the next - the life at once, the cards
/// chosen in turn order and discarded together, then the creatures, then the lands. A player with fewer does all they can.
fn death_cloud(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x as u32;
    if x == 0 {
        return Ok(());
    }
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let losses: Vec<(PlayerId, i32)> = players.iter().map(|&player| (player, x as i32)).collect();
    g.lose_life_together(&losses);
    cantrip_mechanics::each_discards_cards(g, &players, item.object, x)?;
    cantrip_mechanics::each_player_sacrifices(g, item.object, x, |q, id| q.chars(id).is(CardType::Creature))?;
    g.end_sentence();
    cantrip_mechanics::each_player_sacrifices(g, item.object, x, |q, id| q.chars(id).is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], death_cloud), ..oracle::DEATH_CLOUD };
