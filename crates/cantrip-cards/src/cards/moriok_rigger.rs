use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an artifact is put into a graveyard from the battlefield, you may put a +1/+1 counter on this creature." (CR 603.6c):
/// an artifact of any controller, the opponents' included, and no other kind of permanent. The counter is optional (CR 608.2d).
/// Molder Beast and Krenko, Baron of Tin Street print the same trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_PUT_INTO_A_GRAVEYARD_FROM_THE_BATTLEFIELD,
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever an artifact is put into a graveyard from the battlefield, you may put a +1/+1 counter on this creature.",
    )],
    ..oracle::MORIOK_RIGGER
};
