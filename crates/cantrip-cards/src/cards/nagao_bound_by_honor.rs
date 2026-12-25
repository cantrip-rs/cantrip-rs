use cantrip_api::*;
use cantrip_mechanics::{bushido, effects, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Samurai creatures you control get +1/+1 until end of turn" (CR 611.2c): those its controller controls as it resolves, and
/// Samurai read through this card's words (CR 612.2). A creature that enters later is not pumped.
fn samurai_creatures_you_control_get(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let samurai = g.words(item.object).subtype(Subtype::Samurai);
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == you && q.chars(id).has_subtype(samurai), 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        triggered(THIS_ATTACKS, samurai_creatures_you_control_get, "Whenever Nagao attacks, Samurai creatures you control get +1/+1 until end of turn."),
    ],
    ..oracle::NAGAO_BOUND_BY_HONOR
};
