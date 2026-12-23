use cantrip_api::*;
use cantrip_mechanics::{learn, targets};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures. Learn." (CR 701.26a, 701.48a): each target still legal is tapped (CR 608.2b), then learn as
/// its own sentence. Zero targets is a legal choice ("up to"), and learn still happens.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.tap_together(&creatures);
    learn::learn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effect),
    ..oracle::STUDY_BREAK
};
