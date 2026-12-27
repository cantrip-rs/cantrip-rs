use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target artifact. Untap it. It gains haste. At the beginning of the next end step, sacrifice it." (CR 613.1b,
/// 611.2a, 702.10, 603.7): neither the control nor the haste has an end. The delayed ability 0 is set up about the artifact. Nothing at
/// all if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = effects::gain_control_and_untap(g, item, Duration::Indefinite) else { return Ok(()) };
    effects::gain_haste(g, item.object, artifact);
    g.end_sentence();
    delayed::at_next_end_step(g, item, 0, Target::Object(artifact));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effect),
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "At the beginning of the next end step, sacrifice it.")],
    ..oracle::MOMOS_HEIST
};
