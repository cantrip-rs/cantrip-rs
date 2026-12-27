use cantrip_api::*;
use cantrip_mechanics::{overload, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +2/+2 until end of turn." Overloaded (CR 702.96a), each creature you control does (CR 611.2c):
/// the creatures are those on the battlefield as it resolves; the change lasts until the end of the turn (CR 611.2a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_control(g, item);
    instruction(g, |g| {
        for creature in creatures {
            pump(g, item.object, creature, 2, 2);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    overload: Some(mana("{5}{W}")),
    ..oracle::STIRRING_ADDRESS
};
