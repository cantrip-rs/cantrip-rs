use cantrip_api::*;
use cantrip_mechanics::{effects, learn, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature. Learn." (CR 122.1a, 701.48a): the counter, then learn as its own sentence.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    learn::learn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::GUIDING_VOICE
};
