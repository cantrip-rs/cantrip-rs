use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Incandescent Aria deals 3 damage to each nontoken creature." Every creature on the battlefield that is not a token as the
/// spell resolves (CR 608.2c), dealt at once (CR 120.2). A token is an object with `token` set (CR 111.1).
fn incandescent_aria(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where(g, item, 3, |g, id| !g.obj(id).token);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], incandescent_aria),
    ..oracle::INCANDESCENT_ARIA
};
