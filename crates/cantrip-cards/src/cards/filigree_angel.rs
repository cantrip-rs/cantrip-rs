use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 3 life for each artifact you control." (CR 119.3, 608.2c): counted as the ability resolves;
/// Filigree Angel is an artifact itself and counts while it is on the battlefield.
fn gain_3_life_for_each_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts = artifacts_you_control(g, item.controller) as i32;
    effects::gain_life(g, item, 3 * artifacts)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_3_life_for_each_artifact,
        "When this creature enters, you gain 3 life for each artifact you control.",
    )],
    ..oracle::FILIGREE_ANGEL
};
