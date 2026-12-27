use cantrip_api::*;
use cantrip_mechanics::{overload, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature you don't control gets -4/-0 until end of turn." Overloaded (CR 702.96a), each creature you don't control
/// does (CR 611.2c): the creatures are those on the battlefield as it resolves, and the change lasts until the end of the turn
/// (CR 611.2a). Power only; toughness and the creature's abilities are left as they were.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_dont_control(g, item);
    instruction(g, |g| {
        for creature in creatures {
            pump(g, item.object, creature, -4, 0);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL], effect),
    overload: Some(mana("{2}{U}")),
    ..oracle::DOWNSIZE
};
