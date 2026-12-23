use cantrip_api::*;
use cantrip_mechanics::select::{self, exactly, Selection};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "An artifact you control", chosen on resolution (CR 608.2d): not optional, and the Esperzoa may be the only choice (it is an
/// artifact creature); with none it returns nothing.
const ARTIFACT: Selection = Selection::of(exactly(1), &[select::ARTIFACT]).called("artifact");

fn return_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, ARTIFACT)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return an artifact you control to its owner's hand." (CR 603.2)
        triggered(triggers::YOUR_UPKEEP, return_an_artifact, "At the beginning of your upkeep, return an artifact you control to its owner's hand."),
    ],
    ..oracle::ESPERZOA
};
