use cantrip_api::*;
use cantrip_mechanics::{awaken, effects, targets};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on target permanent." (CR 122.1), then awaken 4 (CR 702.113a). One land may be both targets (CR 601.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::two_plus_one_counters_on_target(g, item)?;
    awaken::awaken(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effect),
    ways: &[awaken::way(mana("{6}{G}"), "Awaken 4\u{2014}{6}{G}")],
    ..oracle::EARTHEN_ARMS
};
