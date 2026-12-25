use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with power 2 or less gains haste until end of turn and can't be blocked this turn" (CR 611.2a, 509.1b): both
/// effects on the creature as one instruction (CR 608.2c). Nothing if the target is no longer legal as it resolves (CR 608.2b).
fn gains_haste_and_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Haste);
        g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        gains_haste_and_cant_be_blocked,
        "{R}: Target creature with power 2 or less gains haste until end of turn and can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE_WITH_POWER_2_OR_LESS])],
    ..oracle::BREAK_THROUGH_THE_LINE
};
