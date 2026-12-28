use cantrip_api::*;
use cantrip_mechanics::{protection, pump, triggers};
use cantrip_oracle as oracle;

/// "It gets +2/+0 until end of turn for each other attacking Goblin" (CR 608.2h, 611.2c): the Goblins attacking as the
/// ability resolves (the 2004-10-04 ruling), the word read through this creature's text (CR 612.2).
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let others = g.state().attackers.iter().filter(|a| a.id != item.object && g.chars(a.id).has_subtype(goblin)).count() as i32;
    pump(g, item.object, item.object, 2 * others, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Blue as u8 }>("Protection from blue")],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, it gets +2/+0 until end of turn for each other attacking Goblin.",
    )],
    ..oracle::GOBLIN_PILEDRIVER
};
