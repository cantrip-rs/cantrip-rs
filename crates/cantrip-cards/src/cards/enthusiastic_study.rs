use cantrip_api::*;
use cantrip_mechanics::{effects, learn, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+1 and gains trample until end of turn. Learn." (CR 611.2a, 702.19, 701.48a): the pump is one
/// instruction; learn is its own sentence. A target gone as it resolves makes the whole spell do nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_trample::<3, 1>(g, item)?;
    g.end_sentence();
    learn::learn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::ENTHUSIASTIC_STUDY
};
