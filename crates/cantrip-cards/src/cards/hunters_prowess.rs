use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +3/+3 and gains trample and 'Whenever this creature deals combat damage to a player,
/// draw that many cards.'" (CR 608.2b, 611.2a, 613.1f): one sentence, one instruction. The draw is the creature's own ability,
/// so whoever controls it draws.
fn hunters_prowess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let draw = AbilityRef::delayed(g.card_id(&CARD), 0);
    instruction(g, |g| {
        cantrip_mechanics::pump(g, item.object, creature, 3, 3);
        cantrip_mechanics::trample_until_end_of_turn(g, item.object, creature);
        g.add_effect(item.object, creature, EffectKind::AddAbility(draw), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], hunters_prowess),
    delayed: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, effects::draw_that_many, "Whenever this creature deals combat damage to a player, draw that many cards.").damage_amount()],
    ..oracle::HUNTERS_PROWESS
};
