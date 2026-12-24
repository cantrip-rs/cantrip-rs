use cantrip_api::*;
use cantrip_mechanics::{awaken, effects};
use cantrip_oracle as oracle;

/// "Boiling Earth deals 1 damage to each creature your opponents control." (CR 120.1), then awaken 4 (CR 702.113a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_opponents_control(g, item, 1);
    awaken::awaken(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[awaken::way(mana("{6}{R}"), "Awaken 4\u{2014}{6}{R}")],
    ..oracle::BOILING_EARTH
};
