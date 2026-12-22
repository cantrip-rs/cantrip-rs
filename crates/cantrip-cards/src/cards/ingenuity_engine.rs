use cantrip_api::*;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        ability(
            cost("{1}").and(TAP).and(sacrifice(1, filters::artifact)),
            effects::return_first_target_to_hand,
            "{1}, {T}, Sacrifice an artifact: Return target artifact you control to its owner's hand.",
        )
        .targets(&[targets::ARTIFACT_YOU_CONTROL]),
    ],
    ..oracle::INGENUITY_ENGINE
};
