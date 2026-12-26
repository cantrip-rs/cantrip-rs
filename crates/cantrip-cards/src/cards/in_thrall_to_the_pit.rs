use cantrip_api::*;
use cantrip_mechanics::effects::gain_control_untap_haste;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. If this spell was
/// kicked, sacrifice that creature at the beginning of the next end step." The control, untap and haste are as Threaten's
/// (CR 613.1b, 611.2a, 702.10); the sacrifice is a delayed ability about the creature (CR 603.7), set up only if the spell was
/// kicked (CR 702.33d), and nothing at all if the target is no longer legal (CR 608.2b).
fn gain_control_and_sacrifice_at_end_step_if_kicked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = gain_control_untap_haste(g, item) else { return Ok(()) };
    if item.kicked > 0 {
        delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{B}")),
    spell: spell(&[targets::CREATURE], gain_control_and_sacrifice_at_end_step_if_kicked),
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice that creature.")],
    ..oracle::IN_THRALL_TO_THE_PIT
};
