use cantrip_api::*;
use cantrip_mechanics::{awaken, effects};
use cantrip_oracle as oracle;

/// "All creatures get -2/-2 until end of turn." (CR 611.2c), then awaken 3 (CR 702.113a): the land was no creature as the first
/// sentence was followed, so it is not among those it shrinks.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_all_creatures(g, item.object, -2, -2);
    awaken::awaken(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[awaken::way(mana("{5}{B}{B}"), "Awaken 3\u{2014}{5}{B}{B}")],
    ..oracle::RISING_MIASMA
};
