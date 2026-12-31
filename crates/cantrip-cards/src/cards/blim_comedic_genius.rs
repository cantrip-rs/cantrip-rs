use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, players, targets, triggers};
use cantrip_oracle as oracle;

/// "That player gains control of target permanent you control. Then each player loses life and discards cards equal to the number of
/// permanents they control but don't own" (CR 608.2c, 608.2e): the damaged player is the trigger's subject. Each player's number is
/// counted once, after the change of control. The life is lost by all at once; then each player in turn order chooses their cards,
/// and all are discarded together (CR 101.4). With its one target illegal the ability does nothing at all (CR 608.2b).
fn hand_over_then_each_player_loses_life_and_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let (Some(player), Some(permanent)) = (item.subject.player(), targets::object(g, item, 0)) {
        g.gain_control(item.object, permanent, player, Duration::Indefinite);
    }
    g.end_sentence();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let not_owned = |p: PlayerId| g.permanents_of(p).into_iter().filter(|&id| g.obj(id).owner != p).count() as i32;
    let losses: Vec<(PlayerId, i32)> = players.iter().map(|&p| (p, not_owned(p))).collect();
    g.lose_life_together(&losses);
    let mut chosen = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let count = losses.iter().find(|&&(p, _)| p == player).map_or(0, |&(_, n)| n as u32);
        chosen.extend(choose_from_hand(g, player, item.object, count)?);
        Ok(())
    })?;
    g.discard_together(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        hand_over_then_each_player_loses_life_and_discards,
        "Whenever Blim deals combat damage to a player, that player gains control of target permanent you control. Then each player loses life and discards cards equal to the number of permanents they control but don't own.",
    )
    .targets(&[targets::PERMANENT_YOU_CONTROL])],
    ..oracle::BLIM_COMEDIC_GENIUS
};
