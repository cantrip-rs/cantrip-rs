use cantrip_api::*;
use cantrip_mechanics::learn;
use cantrip_oracle as oracle;

/// "You gain 4 life. Learn." (CR 119.3, 701.48a): the life gain, then learn as its own sentence.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 4);
    learn::learn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::CRAM_SESSION
};
