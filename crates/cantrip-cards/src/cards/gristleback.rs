use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::bloodthirst, effects};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: You gain life equal to this creature's power" (CR 119.3, 113.7a): the power it had on the battlefield,
/// read as it last was (effects::gain_life_equal_to_its_power).
pub static CARD: CardDef = CardDef {
    abilities: &[
        bloodthirst::<1>(),
        ability(SACRIFICE_THIS, effects::gain_life_equal_to_its_power, "Sacrifice this creature: You gain life equal to this creature's power."),
    ],
    ..oracle::GRISTLEBACK
};
