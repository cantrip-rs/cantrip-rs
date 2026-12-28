use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, tokens::create_a_thopter, "When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.")],
    statics: &[static_ability(Layer::Ability, statics::your_artifact_creatures, statics::have_haste, "Artifact creatures you control have haste.")],
    ..oracle::THOPTER_ENGINEER
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
