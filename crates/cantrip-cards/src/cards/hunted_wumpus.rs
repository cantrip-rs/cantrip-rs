use cantrip_api::*;
use cantrip_mechanics::{hand, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Each other player may put a creature card from their hand onto the battlefield" (CR 101.4): every player but this ability's
/// controller, all the chosen cards entering at once.
fn each_other_player_may_put_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    hand::each_may_put_onto_battlefield(g, &others, item.object, select::CREATURE_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        each_other_player_may_put_a_creature,
        "When this creature enters, each other player may put a creature card from their hand onto the battlefield.",
    )],
    ..oracle::HUNTED_WUMPUS
};
