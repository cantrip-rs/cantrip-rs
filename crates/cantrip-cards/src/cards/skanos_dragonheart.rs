use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text.

/// "It gets +X/+X until end of turn, where X is the greatest power among other Dragons you control and Dragon cards in your
/// graveyard." (CR 608.2h, 612.2, 107.1b): one greatest over both, read once as the ability resolves; with none, or a negative
/// one, X is 0.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let you = item.controller;
    let x = g.permanents_of(you).into_iter()
        .filter(|&id| id != item.object)
        .chain(g.state().graveyard_cards(you))
        .filter(|&id| g.chars(id).has_subtype(dragon))
        .filter_map(|id| g.chars(id).power)
        .max()
        .unwrap_or(0)
        .max(0);
    pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow,
        "Whenever Skanos Dragonheart attacks, it gets +X/+X until end of turn, where X is the greatest power among other Dragons you control and Dragon cards in your graveyard.",
    )],
    ..oracle::SKANOS_DRAGONHEART
};
