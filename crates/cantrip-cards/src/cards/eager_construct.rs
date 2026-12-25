use cantrip_api::*;
use cantrip_mechanics::{players, triggers};
use cantrip_oracle as oracle;

/// "Each player may scry 1" (CR 101.4): every player, the active player asked first.
fn each_player_may_scry_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    players::each_may_scry_one(g, item, &everyone)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_player_may_scry_one,
        "When this creature enters, each player may scry 1. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)",
    )],
    ..oracle::EAGER_CONSTRUCT
};
