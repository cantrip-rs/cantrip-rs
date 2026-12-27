use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

const ORE: usize = CounterKind::Ore as usize;

/// "At the beginning of your upkeep and whenever enchanted land becomes tapped" (CR 603.2): one ability with two events.
fn your_upkeep_or_enchanted_land_becomes_tapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::your_upkeep(q, me, event).or_else(|| triggers::attached_permanent_becomes_tapped(q, me.source, event))
}

/// "When the last ore counter is removed from this Aura" (CR 603.2): ore counters came off and left it with none, whoever
/// removed them.
fn the_last_ore_counter_is_removed(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::CountersRemoved { object, kind: CounterKind::Ore, total: 0, .. } if object == me.source => Fired::PLAIN,
        _ => None,
    }
}

/// "Destroy enchanted land and this Aura deals 2 damage to that land's controller" (CR 701.8a, 120.3): the damage is dealt
/// whether or not the land was destroyed, to the player who controls it or controlled it as it left (CR 608.2h). If the land left
/// before the Aura did, the Aura last existed attached to nothing (CR 704.5m): there is no enchanted land and no "that land's
/// controller", so no damage is dealt (as in the 2007-02-01 ruling on Followed Footsteps' "enchanted creature").
fn destroy_enchanted_land_and_deal_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = g.last_attached_to(item.object) else { return Ok(()) };
    attach::destroy_enchanted_land(g, item)?;
    g.damage(item.object, Target::Player(g.controller(land)), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    // "This Aura enters with three ore counters on it." (CR 614.1c, 122.6).
    enters: Some(effects::enters_with_counters::<ORE, 3>),
    abilities: &[
        triggered(
            when_asked(EventMask(EventMask::STEP_BEGAN.0 | EventMask::TAPPED.0), your_upkeep_or_enchanted_land_becomes_tapped),
            effects::remove_a_counter_from_this::<ORE>,
            "At the beginning of your upkeep and whenever enchanted land becomes tapped, remove an ore counter from this Aura.",
        ),
        triggered(
            when_asked(EventMask::COUNTERS, the_last_ore_counter_is_removed),
            destroy_enchanted_land_and_deal_2,
            "When the last ore counter is removed from this Aura, destroy enchanted land and this Aura deals 2 damage to that land's controller.",
        ),
    ],
    ..oracle::ORCISH_MINE
};
