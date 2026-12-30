use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{affinity, effects};
use cantrip_oracle as oracle;

/// "Each opponent discards a card. For each opponent who can't, you draw a card." The discards are made together (the 2024-06-07 ruling),
/// and the draws follow, one for each opponent who couldn't (CR 101.4, 701.9).
fn each_opponent_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cant = effects::each_opponent_discards_a_card_and_those_who_cant(g, item)?;
    for _ in cant {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[triggered(
        THIS_ENTERS,
        each_opponent_discards,
        "When this creature enters, each opponent discards a card. For each opponent who can't, you draw a card.",
    )],
    ..oracle::REFURBISHED_FAMILIAR
};
