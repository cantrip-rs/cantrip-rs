use cantrip_api::*;
use cantrip_mechanics::{copy, targets, your_turn};
use cantrip_oracle as oracle;

/// "an artifact source": the types of the source a copied ability may come from.
const ARTIFACT_SOURCE: u16 = TypeSet::of(&[CardType::Artifact]).0;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(2), copy::copy_target_ability, "Pay 2 life: Copy target activated or triggered ability you control from an artifact source. You may choose new targets for the copy. Activate only during your turn and only once each turn.")
        .targets(&[target(targets::your_ability_from_a_source_of_types::<ARTIFACT_SOURCE>)])
        .once_each_turn()
        .condition(your_turn)],
    ..oracle::SCIENTIST_SUPREME_OF_A_I_M
};
