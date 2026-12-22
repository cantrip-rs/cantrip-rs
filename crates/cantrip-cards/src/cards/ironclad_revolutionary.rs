use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may sacrifice an artifact. If you do, put two +1/+1 counters on this creature and each opponent loses 2 life."
/// (CR 701.21a, 608.2c): with no artifact nothing is asked, and nothing else happens unless one was sacrificed.
fn may_sacrifice_an_artifact_for_counters_and_life_loss(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::artifact_cards(select::up_to(1)))?.is_empty() {
        effects::two_plus_one_counters_on_this(g, item)?;
        effects::each_opponent_loses_2_life(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_sacrifice_an_artifact_for_counters_and_life_loss,
        "When this creature enters, you may sacrifice an artifact. If you do, put two +1/+1 counters on this creature and each opponent loses 2 life.",
    )],
    ..oracle::IRONCLAD_REVOLUTIONARY
};
