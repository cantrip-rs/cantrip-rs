use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Each creature you control named Pack Mastiff gets +1/+0 until end of turn" (CR 611.2c, 201.2): the creatures you control with that
/// name as the ability resolves, this one among them, and none that enter later.
fn pump_each_pack_mastiff(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, name) = (item.controller, g.card_id(&CARD));
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == you && library::object_has_name(q, id, name), 1, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{R}"), pump_each_pack_mastiff, "{1}{R}: Each creature you control named Pack Mastiff gets +1/+0 until end of turn.")],
    ..oracle::PACK_MASTIFF
};
