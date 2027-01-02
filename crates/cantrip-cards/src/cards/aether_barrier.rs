use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost}?", "If you don't, sacrifice a permanent of your choice", "Pay {cost}", "Don't pay").no_default();

/// "Whenever a player casts a creature spell": any player's, read as it stands on the stack (CR 601.2i); the caster is the
/// trigger's subject ("that player").
fn a_player_casts_a_creature_spell(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if q.chars(spell).is(CardType::Creature) => Fired::about(Target::Player(player)),
        _ => None,
    }
}

/// "That player sacrifices a permanent of their choice unless they pay {1}" (CR 118.12a, 701.21a): they decide as the ability
/// resolves, and with no way to pay they sacrifice.
fn sacrifice_unless_they_pay(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let asker = g.item_asker(item, player);
    if g.may_pay(asker, item.object, cost("{1}"), &PAY)? {
        return Ok(());
    }
    sacrifice_chosen(g, player, item.object, 1, |_| true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, a_player_casts_a_creature_spell),
        sacrifice_unless_they_pay,
        "Whenever a player casts a creature spell, that player sacrifices a permanent of their choice unless they pay {1}.",
    )],
    ..oracle::AETHER_BARRIER
};
