use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, waterbend {X}." (CR 701.67a-b, 601.2f): X is announced with the spell and its
/// waterbend cost is paid, tapping an artifact or creature for each generic mana of it (CR 701.67a).
/// "Exile X target creatures you control. Return those cards to the battlefield under their owner's control at the beginning of the
/// next end step." X exact-counts the targets (CR 601.2c, 115.1), and those still legal as it resolves are exiled together (CR 608.2b,
/// 608.2f). The delayed ability carries those cards back at the next end step, each under its owner's control if still exiled
/// (CR 603.7, 603.7c, 400.7); a token ceases to exist and does not return (CR 111.7).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL.counted()], delayed::exile_targets_then_return_at_next_end_step_0),
    // "As an additional cost to cast this spell, waterbend {X}." (CR 701.67a-b, 601.2f)
    additional_cost: Some(Cost::waterbend(0, 1)),
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return those cards to the battlefield under their owner's control at the beginning of the next end step.")],
    ..oracle::WATERBENDERS_RESTORATION
};
