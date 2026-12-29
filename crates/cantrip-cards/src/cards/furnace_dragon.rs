use cantrip_api::*;
use cantrip_mechanics::{affinity, history, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Exile all artifacts." Every artifact on the battlefield, whoever controls it, in one move (CR 406.2, 608.2c).
fn exile_all_artifacts(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let artifacts: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Artifact)).collect();
    g.exile_all(&artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[triggered(
        THIS_ENTERS,
        exile_all_artifacts,
        "When this creature enters, if you cast it from your hand, exile all artifacts.",
    )
    .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::FURNACE_DRAGON
};
