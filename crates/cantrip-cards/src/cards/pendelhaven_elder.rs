use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each 1/1 creature you control gets +1/+2 until end of turn" (CR 611.2c): the creatures you control whose power and toughness are both 1
/// as the ability resolves, counters and effects included, and none that enter or become 1/1 later.
fn each_one_one_creature_you_control_gets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let one_one = |q: &dyn Game, id| q.chars(id).power == Some(1) && q.chars(id).toughness == Some(1);
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == you && one_one(q, id), 1, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, each_one_one_creature_you_control_gets, "{T}: Each 1/1 creature you control gets +1/+2 until end of turn.")],
    ..oracle::PENDELHAVEN_ELDER
};
