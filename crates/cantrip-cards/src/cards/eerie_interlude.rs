use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Exile any number of target creatures you control. Return those cards to the battlefield under their owner's control at the beginning
/// of the next end step." (CR 115.1, 603.7, 400.7): any number of creatures you control are targeted, zero or more (CR 601.2c), and the
/// targets still legal as it resolves are exiled together (CR 608.2b, 608.2f). The delayed ability carries those cards back at the next
/// end step, each under its owner's control if still exiled (CR 603.7c); a token ceases to exist and does not return (CR 111.7).
pub static CARD: CardDef = CardDef {
    spell: spell(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE_YOU_CONTROL }], delayed::exile_targets_then_return_at_next_end_step_0),
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return those cards to the battlefield under their owner's control at the beginning of the next end step.")],
    ..oracle::EERIE_INTERLUDE
};
