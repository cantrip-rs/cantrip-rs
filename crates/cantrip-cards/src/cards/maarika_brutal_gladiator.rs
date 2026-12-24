use cantrip_api::*;
use cantrip_mechanics::{combat, sacrifice_chosen, statics};
use cantrip_oracle as oracle;

/// "If that creature was dealt excess damage this turn" (CR 120.10): by any source, earlier in the turn. A creature that has left
/// the battlefield is still the object it was as it was dealt the damage.
fn was_dealt_excess_damage_this_turn(q: &dyn Query, creature: ObjectId) -> bool {
    q.history().damage_dealt().any(|dealt| dealt.target == Target::Object(creature) && dealt.recipient_excess > 0)
}

/// "Whenever Maarika deals damage to a creature, if that creature was dealt excess damage this turn" (CR 603.2, 603.4): the recipient was a
/// creature as it was dealt the damage (`DamageKind::dealt_to_creature`), whatever it is now. The damage
/// itself is not in the history while its triggers are looked for, so the event says whether it was excess. The creature is the subject.
fn damages_a_creature_dealt_excess_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Object(creature), kind, recipient_excess, .. }
            if *source == me.source
                && kind.dealt_to_creature()
                && (*recipient_excess > 0 || was_dealt_excess_damage_this_turn(q, *creature)) =>
        {
            Fired::about(Target::Object(*creature))
        }
        _ => None,
    }
}

/// "That creature's controller sacrifices a noncreature, nonland permanent" (CR 701.21a): the condition is asked again (CR 603.4), and the
/// creature's controller as this resolves, or the last one it had if it has left the battlefield (CR 608.2h), chooses one.
fn that_creatures_controller_sacrifices_a_noncreature_nonland_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if !was_dealt_excess_damage_this_turn(&*g, creature) {
        return Ok(());
    }
    let controller = g.controller(creature);
    sacrifice_chosen(g, controller, item.object, 1, |chars| !chars.is(CardType::Creature) && !chars.is(CardType::Land)).map(drop)
}

/// "This creature must be blocked if able." (CR 509.1c). Its cost and 7/4 body come from the content JSON.
pub static CARD: CardDef = CardDef {
    must_be_blocked: &[combat::this_must_be_blocked_if_able],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_during_your_turn,
        statics::have_indestructible,
        "As long as it's your turn, Maarika has indestructible.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, damages_a_creature_dealt_excess_damage),
        that_creatures_controller_sacrifices_a_noncreature_nonland_permanent,
        "Whenever Maarika deals damage to a creature, if that creature was dealt excess damage this turn, that creature's controller sacrifices a noncreature, nonland permanent.",
    )],
    ..oracle::MAARIKA_BRUTAL_GLADIATOR
};
