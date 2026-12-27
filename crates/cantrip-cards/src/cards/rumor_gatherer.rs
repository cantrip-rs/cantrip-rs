use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Alliance — Whenever another creature you control enters, scry 1. If this is the second time this ability has resolved this
/// turn, draw a card instead." Earlier resolutions of this ability this turn are read from the event history (CR 603.2, 701.22).
fn alliance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().resolutions(item) == 1 {
        effects::draw(g, item, 1)
    } else {
        effects::scry_one(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        alliance,
        "Alliance \u{2014} Whenever another creature you control enters, scry 1. If this is the second time this ability has resolved this turn, draw a card instead.",
    )],
    ..oracle::RUMOR_GATHERER
};
