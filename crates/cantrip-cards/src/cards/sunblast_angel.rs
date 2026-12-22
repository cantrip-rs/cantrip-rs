use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Destroy all tapped creatures" (CR 701.8): every tapped creature on the battlefield, both players', destroyed at
/// once. A creature that is untapped as the ability resolves is not one of them.
fn destroy_all_tapped_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let tapped: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.obj(id).tapped)
        .collect();
    instruction(g, |g| {
        g.destroy_all(&tapped);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, destroy_all_tapped_creatures, "When this creature enters, destroy all tapped creatures."),
    ],
    ..oracle::SUNBLAST_ANGEL
};
