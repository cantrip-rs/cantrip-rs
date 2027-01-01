use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +1/+0 and gains lifelink and 'When this creature dies, return it to the battlefield tapped
/// under its owner's control.'" (CR 611.2a, 613.1f, 603.10a): one instruction; the granted ability is the creature's, the card's
/// delayed ability. With the target gone nothing happens (CR 608.2b).
fn return_to_action(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.one_instruction(&mut |g| {
        pump(g, item.object, creature, 1, 0);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Lifelink);
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], return_to_action),
    delayed: &[triggered(THIS_DIES, effects::return_it_tapped, "When this creature dies, return it to the battlefield tapped under its owner's control.")],
    ..oracle::RETURN_TO_ACTION
};
