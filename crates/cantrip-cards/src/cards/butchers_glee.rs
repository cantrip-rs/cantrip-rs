use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+0 and gains lifelink until end of turn. Regenerate it." (CR 611.2a, 701.19a, 702.15a).
fn target_creature_gets_lifelink_and_regenerates(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_lifelink::<3, 0>(g, item)?;
    g.end_sentence();
    regenerate::target(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_creature_gets_lifelink_and_regenerates),
    ..oracle::BUTCHERS_GLEE
};
