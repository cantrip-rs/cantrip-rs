use cantrip_api::*;
use cantrip_mechanics::{effects, prepare, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature gains deathtouch until end of turn. Whenever that creature deals combat damage to a player this combat,
/// this creature becomes prepared." (CR 603.7b, 702.2): the second sentence is a delayed triggered ability that lasts this
/// combat and is about that creature (`DelayedWhen::ThisCombat`), made whether or not this creature is still there.
fn deathtouch_and_watch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Deathtouch);
    g.end_sentence();
    g.delayed_trigger_about(DelayedWhen::ThisCombat, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), &[creature]);
    Ok(())
}

/// "Whenever that creature deals combat damage to a player" (CR 510.2): the creature the delayed ability carries.
fn that_creature_deals_combat_damage_to_a_player(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(_), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.event_members().contains(source) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        deathtouch_and_watch,
        "Whenever you attack, target creature gains deathtouch until end of turn. Whenever that creature deals combat damage to a player this combat, this creature becomes prepared.",
    )
    .targets(&[targets::CREATURE])],
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, that_creature_deals_combat_damage_to_a_player),
        prepare::become_prepared,
        "Whenever that creature deals combat damage to a player this combat, this creature becomes prepared.",
    )],
    prepare: Some(&crate::exsanguinate::CARD),
    ..oracle::STENSIAN_SANGUINIST
};
