use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy X target nonblack creatures. Draw X cards." (CR 107.3, 608.2b, 608.2c): X cards whatever was destroyed, or how
/// many targets are still legal; with every target illegal the spell doesn't resolve. X of zero targets and draws nothing.
fn destroy_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.destroy_all(&targets::legal_objects(g, item));
    g.end_sentence();
    g.draw(item.controller, u32::from(item.x));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE.between(TargetSpec::COUNTED, TargetSpec::COUNTED)], destroy_and_draw),
    ..oracle::DREGS_OF_SORROW
};
