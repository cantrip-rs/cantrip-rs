use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, it deals 3 damage divided as you choose among one, two, or three targets" (CR 601.2d, 603.10a): the
/// targets and each one's share are fixed as the trigger is put on the stack, and a target that has since become illegal is left
/// out with its share (CR 608.2b). Gandalf, Spark Starter prints the same division on its enter trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::damage_divided_among_targets, "When this creature dies, it deals 3 damage divided as you choose among one, two, or three targets.")
        .targets(&[targets::ANY.between(1, 3)])
        .divide(Divide { total: 3, reads: None })],
    ..oracle::GANG_OF_DEVILS
};
