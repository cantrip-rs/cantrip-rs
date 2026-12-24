use cantrip_api::*;
use cantrip_mechanics::{awaken, effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand." (CR 400.7), then awaken 3 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    awaken::awaken(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ways: &[awaken::way(mana("{4}{U}"), "Awaken 3\u{2014}{4}{U}")],
    ..oracle::CLUTCH_OF_CURRENTS
};
