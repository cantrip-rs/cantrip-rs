use cantrip_api::*;
use cantrip_mechanics::{effects, learn, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -4/-0 until end of turn. Learn." (CR 611.2a, 701.48a): the power change is one instruction; learn
/// is its own sentence, and a target gone as the spell resolves makes the whole spell do nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-4, 0>(g, item)?;
    g.end_sentence();
    learn::learn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::ARCANE_SUBTRACTION
};
