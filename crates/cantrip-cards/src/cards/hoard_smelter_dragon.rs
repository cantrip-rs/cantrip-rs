use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact. This creature gets +X/+0 until end of turn, where X is that artifact's mana value." (CR 608.2h, 202.3):
/// the mana value is the artifact's as it last existed on the battlefield, read before it is destroyed. An artifact with no mana
/// cost (a Mox) gives 0. If the target has become illegal the whole ability does nothing (CR 608.2b), so no pump either.
fn destroy_target_artifact_and_pump_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(artifact) as i32;
    g.destroy(artifact);
    g.end_sentence();
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{R}"),
        destroy_target_artifact_and_pump_this,
        "{3}{R}: Destroy target artifact. This creature gets +X/+0 until end of turn, where X is that artifact's mana value.",
    )
    .targets(&[targets::ARTIFACT])],
    ..oracle::HOARD_SMELTER_DRAGON
};
