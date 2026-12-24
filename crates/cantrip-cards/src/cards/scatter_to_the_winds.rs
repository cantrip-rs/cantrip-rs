use cantrip_api::*;
use cantrip_mechanics::{awaken, effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell." (CR 701.6a), then awaken 3 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    awaken::awaken(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effect),
    ways: &[awaken::way(mana("{4}{U}{U}"), "Awaken 3\u{2014}{4}{U}{U}")],
    ..oracle::SCATTER_TO_THE_WINDS
};
