use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, targets};
use cantrip_oracle as oracle;

/// "{7}: Create a token that's a copy of target artifact. That token gains haste. Exile it at the beginning of the next end step"
/// (CR 707.2, 613.1f, 603.7c): the token has the target's copiable values; haste is an effect on the token, not a copiable value.
/// The delayed ability carries the token this resolution made, so it exiles that token and not a later permanent (CR 400.7).
/// Nothing if the target is no longer legal (CR 608.2b).
fn copy_artifact_with_haste_exiled_at_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(artifact);
    let tokens = copy::create_token_copy_with_haste(g, item, values, Duration::Indefinite)?;
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}"),
        copy_artifact_with_haste_exiled_at_end_step,
        "{7}: Create a token that's a copy of target artifact. That token gains haste. Exile it at the beginning of the next end step.",
    )
    .targets(&[targets::ARTIFACT])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::COGWORK_ASSEMBLER
};
