use cantrip_api::*;
use cantrip_mechanics::{awaken, effects, targets};
use cantrip_oracle as oracle;

/// "Put target creature on top of its owner's library." (CR 401.1), then awaken 4 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::put_first_target_on_top_of_library(g, item)?;
    awaken::awaken(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ways: &[awaken::way(mana("{4}{W}{U}"), "Awaken 4\u{2014}{4}{W}{U}")],
    ..oracle::ROIL_SPOUT
};
