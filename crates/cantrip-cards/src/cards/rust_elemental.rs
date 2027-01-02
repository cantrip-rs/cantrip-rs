use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice another artifact. If you can't, tap this creature and you lose 4 life." (CR 701.21a, 608.2d, 101.3): the choice is
/// which artifact, never whether (the ruling); only when none was sacrificed does the rest happen.
fn sacrifice_another_artifact_or_tap_and_lose_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let another = select::another_artifact_permanents(select::as_many_as_can(1));
    if effects::may_sacrifice(g, item.controller, item.object, another)?.is_empty() {
        g.tap(item.object);
        g.lose_life(item.controller, 4);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_another_artifact_or_tap_and_lose_four,
        "At the beginning of your upkeep, sacrifice another artifact. If you can't, tap this creature and you lose 4 life.",
    )],
    ..oracle::RUST_ELEMENTAL
};
