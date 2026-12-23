use cantrip_api::*;
use cantrip_mechanics::{awaken, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature or planeswalker." (CR 701.8a), then awaken 4 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    awaken::awaken(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effect),
    ways: &[awaken::way(mana("{5}{B}{B}"), "Awaken 4\u{2014}{5}{B}{B}")],
    ..oracle::RUINOUS_PATH
};
