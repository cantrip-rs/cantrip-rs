use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +0/+2 and another target creature gets -2/-0." (CR 611.2a, 115.3): one sentence, so
/// one instruction (CR 613.6); each target is judged on its own as this resolves (CR 608.2b).
fn pump_and_shrink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        if let Some(creature) = targets::object(g, item, 0) {
            pump(g, item.object, creature, 0, 2);
        }
        if let Some(other) = targets::object(g, item, 1) {
            pump(g, item.object, other, -2, 0);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], pump_and_shrink),
    ..oracle::ROOKIE_MISTAKE
};
