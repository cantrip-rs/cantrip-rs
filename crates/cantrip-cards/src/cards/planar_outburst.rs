use cantrip_api::*;
use cantrip_mechanics::{awaken, effects};
use cantrip_oracle as oracle;

/// "Destroy all nonland creatures." (CR 701.8a), at once, then awaken 4 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut creatures = effects::creatures_on_the_battlefield(g);
    creatures.retain(|&id| !g.chars(id).is(CardType::Land));
    g.destroy_all(&creatures);
    awaken::awaken(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[awaken::way(mana("{5}{W}{W}{W}"), "Awaken 4\u{2014}{5}{W}{W}{W}")],
    ..oracle::PLANAR_OUTBURST
};
