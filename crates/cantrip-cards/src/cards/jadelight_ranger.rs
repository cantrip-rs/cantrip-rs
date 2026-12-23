use cantrip_api::*;
use cantrip_mechanics::{explore, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, it explores, then it explores again." Two whole explores (CR 701.44a) one after the other: the second
/// reveals the next card after the first has been dealt with, so a nonland card left on top is revealed again.
fn explores_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    explore(g, item.object)?;
    explore(g, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, explores_twice, "When this creature enters, it explores, then it explores again.")],
    ..oracle::JADELIGHT_RANGER
};
