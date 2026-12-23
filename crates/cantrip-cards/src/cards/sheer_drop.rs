use cantrip_api::*;
use cantrip_mechanics::{awaken, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target tapped creature." (CR 701.8a), then awaken 3 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    awaken::awaken(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::TAPPED_CREATURE], effect),
    ways: &[awaken::way(mana("{5}{W}"), "Awaken 3\u{2014}{5}{W}")],
    ..oracle::SHEER_DROP
};
