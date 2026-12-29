use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "X target creatures can't be blocked this turn. Until end of turn, those creatures gain 'Whenever this creature deals combat
/// damage to a player, draw a card.'" (CR 601.2c, 608.2b, 611.2a, 613.1f): the X targets still legal as it resolves are the
/// creatures of both sentences; each sentence is one instruction, and the draw is the creature's own ability, so its
/// controller draws.
fn open_into_wonder(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    let draw = AbilityRef::delayed(g.card_id(&CARD), 0);
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::AddAbility(draw), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.counted()], open_into_wonder),
    delayed: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, |g, item| effects::draw(g, item, 1), "Whenever this creature deals combat damage to a player, draw a card.")],
    ..oracle::OPEN_INTO_WONDER
};
