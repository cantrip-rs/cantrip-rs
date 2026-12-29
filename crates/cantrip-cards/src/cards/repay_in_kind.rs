use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player's life total becomes the lowest life total among all players." (CR 119.5, 101.4): the lowest as the spell
/// resolves; every other player loses the difference (the ruling), all in one event. A player who can't lose life keeps theirs.
fn each_becomes_the_lowest(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let totals: Vec<(PlayerId, i32)> = g.state().apnap().map(|player| (player, g.state().player(player).life)).collect();
    let Some(lowest) = totals.iter().map(|&(_, life)| life).min() else { return Ok(()) };
    let losses: Vec<Together> = totals
        .into_iter()
        .filter(|&(_, life)| life != lowest)
        .map(|(player, life)| Together::Life { player, amount: lowest - life })
        .collect();
    g.together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_becomes_the_lowest), ..oracle::REPAY_IN_KIND };
