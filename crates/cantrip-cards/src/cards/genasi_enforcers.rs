use cantrip_api::*;
use cantrip_mechanics::{effects, library, myriad};
use cantrip_oracle as oracle;

/// "Creatures you control named Genasi Enforcers get +1/+0 until end of turn" (CR 611.2c, 201.2): the creatures you control with
/// that name as the ability resolves, and none that appear later.
fn pump_those_named(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, name) = (item.controller, g.card_id(&CARD));
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == you && library::object_has_name(q, id, name), 1, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        myriad::TRIGGER,
        ability(cost("{1}{R}"), pump_those_named, "{1}{R}: Creatures you control named Genasi Enforcers get +1/+0 until end of turn."),
    ],
    delayed: &[myriad::EXILE],
    ..oracle::GENASI_ENFORCERS
};
