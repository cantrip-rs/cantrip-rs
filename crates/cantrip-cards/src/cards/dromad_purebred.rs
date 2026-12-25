use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt damage, you gain 1 life" (CR 120.3e, 603.2): damage marked on this creature makes its
/// trigger go on the stack, and the controller of the trigger, not the source of the damage, gains the 1 life.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::gain_one_life,
        "Whenever this creature is dealt damage, you gain 1 life.",
    )],
    ..oracle::DROMAD_PUREBRED
};
