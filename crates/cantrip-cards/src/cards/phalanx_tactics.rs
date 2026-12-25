use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +2/+1 until end of turn. Each other creature you control gets +1/+1 until end of turn." "Other"
/// leaves out the target. Two sentences, carried out in order (CR 608.2c): the others are the creatures you control once the target has
/// got its +2/+1 (CR 611.2c), which may have ended an effect giving you control of one. Nothing happens, to the others either, if the
/// target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    pump(g, item.object, target, 2, 1);
    g.end_sentence();
    let others: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| id != target && g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in others {
            pump(g, item.object, id, 1, 1);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], effect), ..oracle::PHALANX_TACTICS };
