use cantrip_api::*;
use cantrip_mechanics::{goad, targets};
use cantrip_oracle as oracle;

const DUTY: Duration = Duration::WhileCounter(CounterKind::Duty);

/// "Return target creature card from an opponent's graveyard to the battlefield under their control with a duty counter on it"
/// (CR 122.6, 614.1c), then what holds "for as long as that creature has a duty counter on it" (CR 611.2b): the effects end for good
/// with the last such counter, and never begin if it entered with none. "You" stays this spell's controller.
fn return_with_a_duty(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(card).owner;
    let creature = g.put_onto_battlefield_with_counters(card, owner, false, &[(CounterKind::Duty, 1)])?;
    if !g.is_on_battlefield(creature) || g.obj(creature).counters(CounterKind::Duty) == 0 {
        return Ok(());
    }
    instruction(g, |g| {
        goad::goad_for(g, item, creature, DUTY);
        g.add_effect(item.object, creature, EffectKind::CantAttackPlayer { player: item.controller, planeswalkers: true, battles: true }, DUTY);
        g.add_effect(item.object, creature, EffectKind::BlockRestriction { card: item.ability.card, index: 0 }, DUTY);
    });
    Ok(())
}

/// "It can't block creatures you control" (CR 509.1b): `on` is the creature returned, and "you" is the controller of the effect on it.
fn doesnt_block_the_spells_controller(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    let this = q.card_id(&CARD);
    blocker != on
        || !q.state().effects.iter().any(|e| {
            e.affected == on && matches!(e.kind, EffectKind::BlockRestriction { card, .. } if card == this) && e.controller == q.controller(attacker)
        })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_AN_OPPONENTS_GRAVEYARD], return_with_a_duty),
    lasting_block_rules: &[LastingBlockRule {
        text: "Can't block creatures controlled by the player who cast Immortal Obligation",
        allows: doesnt_block_the_spells_controller,
    }],
    ..oracle::IMMORTAL_OBLIGATION
};
