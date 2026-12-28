use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, history, tokens};
use cantrip_oracle as oracle;

/// "Whenever a creature you control enters, if you cast it" (CR 603.2, 603.4, 603.6a): a creature under its controller's control
/// that entered as the spell that resolved, which the history says its controller cast. The creature is the trigger's subject.
fn creature_you_control_enters_if_you_cast_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, new, to, reason: ZoneReason::Resolve, .. } = event else { return None };
    if to.is(ZoneKind::Battlefield)
        && q.controller(*new) == me.controller
        && q.chars(*new).is(CardType::Creature)
        && q.history().cast_of(*old).is_some_and(|cast| cast.player == me.controller)
    {
        return Fired::about(Target::Object(*new));
    }
    None
}

/// "Destroy that creature, then create a 2/2 black Zombie Druid creature token" (CR 701.8, 111.1, 608.2c): the token is made
/// whether or not the creature was destroyed (indestructible) or is still there. "If you cast it" is asked again first (CR 603.4),
/// of the ability's controller: a copy of the ability put on the stack by another player (Return the Favor, CR 707.10) is
/// controlled by a player who did not cast the creature, and does nothing.
fn destroy_it_then_create_a_zombie_druid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(entered) = item.subject.object() else { return Ok(()) };
    if !history::cast_of(g, entered).is_some_and(|cast| cast.player == item.controller) {
        return Ok(());
    }
    g.destroy(entered);
    tokens::create(g, item.controller, &tokens::ZOMBIE_DRUID, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::creature_spells_you_cast_cost_less::<2>],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_you_control_enters_if_you_cast_it),
        destroy_it_then_create_a_zombie_druid,
        "Whenever a creature you control enters, if you cast it, destroy that creature, then create a 2/2 black Zombie Druid creature token.",
    )],
    ..oracle::THE_SIBSIG_CEREMONY
};
