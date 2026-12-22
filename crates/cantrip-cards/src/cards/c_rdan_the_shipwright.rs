use cantrip_api::*;
use cantrip_mechanics::{hand, players, select, triggers, vote};
use cantrip_oracle as oracle;

/// "Each player draws a card for each vote they received. Each player who received no votes may put a permanent card from their
/// hand onto the battlefield": the draws in turn order from the active player, then each player without a vote in turn order
/// puts theirs before the next decides (the ruling).
fn secret_council(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let votes = vote::secretly_for_players(g, item, false)?;
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    for &player in &everyone {
        g.draw(player, count_u32(votes.iter().filter(|&&voted_for| voted_for == player).count()));
    }
    let without: Vec<PlayerId> = everyone.into_iter().filter(|player| !votes.contains(player)).collect();
    players::each_in_turn(g, &without, |g, player| {
        let rule = select::Selection::of(select::up_to(1), &[select::PERMANENT_CARD]).called("permanent");
        hand::may_put_up_to_onto_battlefield(g, player, item.object, rule)?;
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        secret_council,
        "Secret council — Whenever Círdan enters or attacks, each player secretly votes for a player, then those votes are revealed. Each player draws a card for each vote they received. Each player who received no votes may put a permanent card from their hand onto the battlefield.",
    )],
    ..oracle::C_RDAN_THE_SHIPWRIGHT
};
