use cantrip_api::*;
use cantrip_mechanics::{pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Attach up to one target Equipment to her. Then up to one other target attacking creature gets +X/+0 until end of turn, where X
/// is Amy Rose's power." (CR 701.3a, 608.2c, 608.2h): the Equipment may be any player's; X is read after it is attached, as
/// Amy Rose last existed if she has left, negative as 0. Each target that has become illegal is left out.
fn attach_then_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(equipment) = targets::object(g, item, 0)
        && targets::permanent(g, item.object)
    {
        g.attach(equipment, item.object);
    }
    g.end_sentence();
    let Some(creature) = targets::object(g, item, 1) else { return Ok(()) };
    let x = targets::power_or_last_known(g, item.object).max(0);
    pump(g, item.object, creature, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        attach_then_pump,
        "Whenever Amy Rose attacks, attach up to one target Equipment to her. Then up to one other target attacking creature gets +X/+0 until end of turn, where X is Amy Rose's power.",
    )
    .targets(&[
        up_to_one(targets::EQUIPMENT.filter).labelled("Equipment to attach"),
        up_to_one(targets::ANOTHER_ATTACKING_CREATURE.filter).labelled("Attacking creature to pump"),
    ])],
    ..oracle::AMY_ROSE
};
