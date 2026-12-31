use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Exile target artifact or land. Structural Distortion deals 2 damage to that permanent's controller." (CR 608.2c, 608.2h,
/// 701.13a): the controller is the permanent's as it last existed, read before it leaves.
fn distort(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    g.exile_all(&[permanent]);
    g.end_sentence();
    g.damage(item.object, Target::Player(controller), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_LAND], distort),
    ..oracle::STRUCTURAL_DISTORTION
};
