use cantrip_api::*;
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "Exile all attacking creatures" (CR 508.1k, 506.4): every creature attacking as the ability resolves, whoever attacks,
/// exiled together (CR 608.2f). With none, as outside combat, nothing happens (the ruling).
fn exile_all_attacking_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.is_attacking(id)).collect();
    g.exile_all(&attackers);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_all_attacking_creatures,
        "When this creature enters, if you cast it from your hand, exile all attacking creatures.",
    )
    .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::ANGEL_OF_THE_DIRE_HOUR
};
