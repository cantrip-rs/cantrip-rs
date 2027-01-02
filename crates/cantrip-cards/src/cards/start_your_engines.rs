use cantrip_api::*;
use cantrip_mechanics::{crew, effects};
use cantrip_oracle as oracle;

/// "Vehicles you control become artifact creatures until end of turn. Creatures you control get +2/+0 until end of turn."
/// (CR 611.2c): each set is the one there is as its sentence is done, so a Vehicle made a creature by the first gets +2/+0
/// (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crew::vehicles_you_control_become_artifact_creatures(g, item);
    g.end_sentence();
    effects::creatures_you_control_get::<2, 0>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::START_YOUR_ENGINES };
