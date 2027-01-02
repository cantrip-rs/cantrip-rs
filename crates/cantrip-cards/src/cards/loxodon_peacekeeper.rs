use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// The players with the lowest life total: one player, or the tied ones.
fn lowest_life_players(g: &dyn Game) -> Vec<PlayerId> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let life = |p: PlayerId| i64::from(g.state().player(p).life);
    let Some(lowest) = players.iter().map(|&p| life(p)).min() else { return Vec::new() };
    players.into_iter().filter(|&p| life(p) == lowest).collect()
}

/// "The player with the lowest life total gains control of this creature. If two or more players are tied for lowest life total, you
/// choose one of them, and that player gains control of this creature" (CR 608.2d, 611.2a): judged and chosen as it resolves.
fn lowest_life_gains_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.object;
    let tied = lowest_life_players(g);
    let new_controller = match tied.len() {
        0 => None,
        1 => Some(tied[0]),
        _ => choose::player_about(g, item.controller, me, tied, "GainControlOf", me)?,
    };
    let Some(new_controller) = new_controller else { return Ok(()) };
    g.gain_control(me, me, new_controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        lowest_life_gains_control,
        "At the beginning of your upkeep, the player with the lowest life total gains control of this creature. If two or more players are tied for lowest life total, you choose one of them, and that player gains control of this creature.",
    )],
    ..oracle::LOXODON_PEACEKEEPER
};
