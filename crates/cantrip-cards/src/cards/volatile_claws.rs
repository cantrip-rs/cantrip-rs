use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Until end of turn, creatures you control get +2/+0 and gain all creature types." (CR 611.2c): the creatures the controller
/// has as this resolves, and none that comes later; the types apply in layer 4 (CR 613.1d), the +2/+0 in layer 7c (CR 613.4c),
/// one sentence and so one instruction (CR 613.6).
fn claws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for id in effects::pump_creatures_you_control(g, item, 2, 0) {
            g.add_effect(item.object, id, EffectKind::AddAllCreatureTypes, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], claws), ..oracle::VOLATILE_CLAWS };
