use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target artifact. It can't be regenerated. Create X 1/1 green Saproling creature tokens, where X is that artifact's mana
/// value" (CR 701.19c, 111.1): the mana value is read before the artifact is destroyed, so it is the artifact's own, as it last
/// existed (CR 608.2h). An artifact of mana value 0 makes no tokens.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(artifact);
    destroy_target_no_regen(g, item, 0);
    tokens::create(g, item.controller, &tokens::SAPROLING, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effect),
    ..oracle::ARTIFACT_MUTATION
};
