use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. Its controller gains 4 life." (CR 701.8, 119.3). The controller is the one the
/// permanent had as the spell resolved, read before it is destroyed (CR 608.2h), and gains the life whether or not it was
/// destroyed (indestructible, regenerated: the ruling); an illegal target makes the spell do nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    g.destroy(permanent);
    g.end_sentence();
    g.gain_life(controller, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effect), ..oracle::NATURES_CLAIM };
