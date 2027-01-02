use cantrip_api::*;
use cantrip_mechanics::{modified, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control, then each modified creature you control deals damage equal to its power
/// to target creature you don't control." (CR 608.2b, 608.2c, 700.9, 120.3): the modified creatures are those there after the
/// counter, and they deal their damage at once. Each half happens if its own target is still legal (the rulings); a creature of
/// power 0 or less deals none (CR 107.1b).
fn slam(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(yours) = targets::object(g, item, 0) {
        g.add_counters(yours, CounterKind::PlusOne, 1);
        g.end_sentence();
    }
    let Some(theirs) = targets::object(g, item, 1) else { return Ok(()) };
    let damage: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && modified::is_modified(g, id))
        .map(|id| (id, Target::Object(theirs), g.chars(id).power.unwrap_or(0).max(0) as u32))
        .collect();
    g.damage_together(&damage);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], slam),
    ..oracle::SIGNATURE_SLAM
};
