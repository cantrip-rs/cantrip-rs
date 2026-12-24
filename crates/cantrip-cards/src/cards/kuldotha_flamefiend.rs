use cantrip_api::*;
use cantrip_mechanics::{damage_divided, effects, select, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may sacrifice an artifact. If you do, this creature deals 4 damage divided as you choose among any number of targets" (CR 608.2d,
/// 601.2d): the targets and their shares are fixed as the trigger goes on the stack, before anyone knows whether an artifact will be
/// sacrificed; that is chosen as it resolves.
fn sacrifice_an_artifact_for_divided_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifact = select::artifact_cards(select::up_to(1));
    if !effects::may_sacrifice(g, item.controller, item.object, artifact)?.is_empty() {
        damage_divided(g, item);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        sacrifice_an_artifact_for_divided_damage,
        "When this creature enters, you may sacrifice an artifact. If you do, this creature deals 4 damage divided as you choose among any number of targets.",
    )
    .targets(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)])
    .divide(Divide { total: 4, reads: None })],
    ..oracle::KULDOTHA_FLAMEFIEND
};
