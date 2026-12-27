use cantrip_api::*;
use cantrip_mechanics::{overload, targets};
use cantrip_oracle as oracle;

/// "Mizzium Mortars deals 4 damage to target creature you don't control." Overloaded (CR 702.96a), it deals 4 damage to each
/// creature you don't control. The damage is dealt at once (CR 120.3, 608.2c), and a target that has become
/// illegal is simply not dealt damage (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_dont_control(g, item);
    let hits: Vec<(ObjectId, Target, u32)> = creatures.into_iter().map(|creature| (item.object, Target::Object(creature), 4)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL], effect),
    overload: Some(mana("{3}{R}{R}{R}")),
    ..oracle::MIZZIUM_MORTARS
};
