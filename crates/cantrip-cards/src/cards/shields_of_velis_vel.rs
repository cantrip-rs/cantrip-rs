use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Creatures target player controls get +0/+1 and gain all creature types until end of turn." (CR 611.2c, 608.2b): the
/// creatures the player controls as this resolves and none that comes later; the types apply in layer 4 (CR 613.1d), the
/// +0/+1 in layer 7c (CR 613.4c), one sentence and so one instruction (CR 613.6). Changeling is a core keyword.
fn shields(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for &id in &creatures {
            g.add_effect(item.object, id, EffectKind::AddAllCreatureTypes, Duration::EndOfTurn);
            pump(g, item.object, id, 0, 1);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], shields), ..oracle::SHIELDS_OF_VELIS_VEL };
