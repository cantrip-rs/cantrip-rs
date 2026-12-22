use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::damage_divided_among_targets, "When Gandalf enters, he deals 3 damage divided as you choose among one, two, or three targets.")
        .targets(&[targets::ANY.between(1, 3)])
        .divide(Divide { total: 3, reads: None })],
    ..oracle::GANDALF_SPARK_STARTER
};
