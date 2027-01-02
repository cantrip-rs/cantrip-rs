use cantrip_api::*;
use cantrip_mechanics::{counter_target_spell_or_ability, creatures_you_control, targets};
use cantrip_oracle as oracle;

/// "Counter target spell, activated ability, or triggered ability. Its controller loses life equal to the number of creatures
/// you control." (CR 701.6a, 608.2c, 119.3): the controller it had on the stack loses the life even when it can't be
/// countered, the creatures counted then. With the target illegal the spell doesn't resolve (CR 608.2b).
fn counter_then_its_controller_loses_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(controller) = counter_target_spell_or_ability(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    let creatures = creatures_you_control(g, item.controller) as i32;
    if creatures > 0 {
        g.lose_life(controller, creatures);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_OR_ABILITY], counter_then_its_controller_loses_life),
    ..oracle::DENY_THE_WITCH
};
