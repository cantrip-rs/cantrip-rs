use cantrip_api::*;
use cantrip_mechanics::{effects, fight, pump, snow, targets};
use cantrip_oracle as oracle;

/// "If you control three or more snow permanents, the creature you control gets +1/+0 and gains indestructible until end of
/// turn. Then those creatures fight each other." The count is made once, as the spell resolves (CR 608.2h), from its controller's
/// snow permanents. The pump and the indestructible are one instruction (CR 608.2c), so they are judged together. Each target is
/// judged on its own (CR 608.2b): the pump goes to the creature you control only if it is still legal, and then comes
/// the fight, which needs both creatures (CR 701.14b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if snow::permanents_you_control(g, item.controller) >= 3 {
        if let Some(mine) = targets::object(g, item, 0) {
            g.one_instruction(&mut |g| {
                pump(g, item.object, mine, 1, 0);
                effects::gain_indestructible_until_end_of_turn(g, item.object, mine);
                Ok(())
            })?;
        }
    }
    fight::targets_fight(g, item, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], effect),
    ..oracle::BLIZZARD_BRAWL
};
