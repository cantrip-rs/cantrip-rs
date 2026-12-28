use cantrip_api::*;
use cantrip_mechanics::{awaken, effects};
use cantrip_oracle as oracle;

/// "Destroy all nonland creatures." (CR 701.8a), at once, then awaken 4 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_all_creatures_not_of_type::<{ CardType::Land as u8 }>(g, item)?;
    awaken::awaken(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[awaken::way(mana("{5}{W}{W}{W}"), "Awaken 4\u{2014}{5}{W}{W}{W}")],
    ..oracle::PLANAR_OUTBURST
};
