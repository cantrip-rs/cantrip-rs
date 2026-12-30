use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. If that land was nonbasic, Molten Rain deals 2 damage to the land's controller." (CR 608.2h): whether the
/// land was nonbasic and who controlled it are read from its last known state once it is destroyed.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    if !g.chars(land).supertypes.basic {
        g.damage(item.object, Target::Player(g.controller(land)), 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effect),
    ..oracle::MOLTEN_RAIN
};
