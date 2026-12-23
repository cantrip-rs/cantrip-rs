use cantrip_api::*;
use cantrip_mechanics::{awaken, effects};
use cantrip_oracle as oracle;

/// "Draw two cards." (CR 121.1), then awaken 4 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    awaken::awaken(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[awaken::way(mana("{5}{U}"), "Awaken 4\u{2014}{5}{U}")],
    ..oracle::COASTAL_DISCOVERY
};
