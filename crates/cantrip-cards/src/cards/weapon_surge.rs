use cantrip_api::*;
use cantrip_mechanics::{effects, overload, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +1/+0 and gains first strike until end of turn." Overloaded (CR 702.96a), each creature
/// you control does (CR 611.2c): the creatures are those on the battlefield as it resolves. One instruction for all of
/// them, the power and the keyword (CR 611.2a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_control(g, item);
    instruction(g, |g| {
        for creature in creatures {
            pump(g, item.object, creature, 1, 0);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::FirstStrike);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    overload: Some(mana("{1}{R}")),
    ..oracle::WEAPON_SURGE
};
