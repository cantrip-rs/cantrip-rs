use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This creature gets +1/+0 until end of turn, then scry 1" (CR 611.2a, 701.22, 608.2c): the pump first, only while this creature is
/// still on the battlefield, then the scry, whatever became of it.
fn pump_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets::<1, 0>(g, item)?;
    g.end_sentence();
    effects::scry(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST,
        pump_then_scry,
        "Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn, then scry 1.",
    )],
    ..oracle::BURNING_PROPHET
};
