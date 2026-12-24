use cantrip_api::*;
use cantrip_mechanics::{copy, demonstrate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_YOU_CONTROL], copy::create_token_copy_of_target),
    abilities: &[demonstrate::trigger("Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)")],
    ..oracle::REPLICATION_TECHNIQUE
};
