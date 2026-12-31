use cantrip_api::*;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Hulk enters, destroy all artifacts." (CR 603.6a, 701.8a): every artifact goes at once, yours too. "Hulk attacks each combat
/// if able." (CR 508.1d). Trample is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_all_of_type::<{ CardType::Artifact as u8 }>,
        "When Hulk enters, destroy all artifacts.",
    )],
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "Hulk attacks each combat if able.")],
    ..oracle::HULK_ALWAYS_ANGRY
};
