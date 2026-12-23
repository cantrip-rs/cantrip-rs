use cantrip_api::*;
use cantrip_mechanics::{devotion, effects};
use cantrip_oracle as oracle;

/// "Skyreaping deals damage to each creature with flying equal to your devotion to green." (CR 120.3, 702.9): the devotion is
/// counted once, as the spell resolves - green read through the words of this card's text (CR 612) - and all the damage is
/// dealt at once.
fn damage_each_flier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = g.words(item.object).color(Color::Green);
    let amount = devotion::devotion(g, item.controller, color) as u32;
    effects::damage_each_creature_with_flying(g, item, amount)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], damage_each_flier),
    ..oracle::SKYREAPING
};
