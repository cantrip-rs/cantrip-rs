use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// Whether `player`'s life total could become `total` (CR 119.7, 119.8): the one they have always could.
fn could_have(g: &dyn Game, player: PlayerId, total: i32) -> bool {
    match total.cmp(&g.state().player(player).life) {
        std::cmp::Ordering::Less => g.can_lose_life(player),
        std::cmp::Ordering::Equal => true,
        std::cmp::Ordering::Greater => g.can_gain_life(player),
    }
}

/// Whether each of `totals` could go to a player of its own among `players`, as many as there are of them.
fn could_all_go(g: &dyn Game, totals: &[i32], players: &[PlayerId]) -> bool {
    let Some((&total, rest)) = totals.split_first() else { return true };
    players.iter().any(|&player| {
        let others: Vec<PlayerId> = players.iter().copied().filter(|&p| p != player).collect();
        could_have(g, player, total) && could_all_go(g, rest, &others)
    })
}

/// "Redistribute any number of players' life totals." (CR 119.5, 119.7, 119.8, 101.4): the spell's controller says of each life total,
/// their own first and then in turn order, whose it becomes; one that goes back to the player who had it is a total not redistributed.
/// A player who can't gain or lose the life for a total is not offered it, nor one whose getting it would leave a later total nobody could
/// get. Then every player gains or loses the difference in one event.
fn redistribute_life_totals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let players: Vec<PlayerId> = std::iter::once(you).chain(g.state().apnap().filter(|&p| p != you)).collect();
    let totals: Vec<i32> = players.iter().map(|&p| g.state().player(p).life).collect();
    let mut without = players.clone();
    let mut becomes: Vec<(PlayerId, i32)> = Vec::new();
    for (i, &total) in totals.iter().enumerate() {
        let candidates: Vec<PlayerId> = without
            .iter()
            .copied()
            .filter(|&player| {
                let others: Vec<PlayerId> = without.iter().copied().filter(|&p| p != player).collect();
                could_have(g, player, total) && could_all_go(g, &totals[i + 1..], &others)
            })
            .collect();
        let chosen = match candidates[..] {
            [only] => Some(only),
            _ => choose::player(g, you, item.object, candidates, "Get the life total of", total.max(0).unsigned_abs())?,
        };
        let Some(player) = chosen else { return Ok(()) };
        without.retain(|&p| p != player);
        becomes.push((player, total));
    }
    let changes: Vec<Together> =
        g.state().apnap().filter_map(|p| becomes.iter().find(|&&(player, _)| player == p)).map(|&(player, total)| Together::Life { player, amount: total - g.state().player(player).life }).collect();
    g.together(&changes);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], redistribute_life_totals), ..oracle::REVERSE_THE_SANDS };
