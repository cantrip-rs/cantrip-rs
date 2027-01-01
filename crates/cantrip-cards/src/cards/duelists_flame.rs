use cantrip_api::*;
use cantrip_mechanics::{effects, library, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Target blocked creature you control" (CR 115.1, 509.1h): one stays blocked though its blockers leave.
fn blocked_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.is_blocked(id))
}

/// "Until end of turn, target blocked creature you control gets +X/+0 and gains trample and '...'" (CR 611.2a, 613.6): one effect, the
/// granted ability the card's delayed ability.
fn flame(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.one_instruction(&mut |g| {
        pump(g, item.object, creature, item.x as i32, 0);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(blocked_creature_you_control)], flame),
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        library::look_at_that_many_exile_a_nonland_and_may_cast_it,
        "Whenever this creature deals combat damage to a player, look at that many cards from the top of your library. Exile up to one nonland card from among them and put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost.",
    )
    .damage_amount()],
    ..oracle::DUELISTS_FLAME
};
