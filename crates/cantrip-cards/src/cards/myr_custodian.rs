use cantrip_api::*;
use cantrip_mechanics::{effects, players, triggers};
use cantrip_oracle as oracle;

/// "Scry 2. Then each opponent may scry 1" (CR 608.2c): the controller's scry is done before the first opponent, in turn order, is
/// asked.
fn scry_two_then_each_opponent_may_scry_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 2)?;
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    players::each_may_scry_one(g, item, &opponents)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        scry_two_then_each_opponent_may_scry_one,
        "When this creature enters, scry 2. Then each opponent may scry 1. (To scry X, a player looks at the top X cards of their library, then puts any number of them on the bottom and the rest on top in any order.)",
    )],
    ..oracle::MYR_CUSTODIAN
};
