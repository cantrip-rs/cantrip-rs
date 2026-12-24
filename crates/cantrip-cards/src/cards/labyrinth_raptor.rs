use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_one_of};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with menace becomes blocked" (CR 509.3c, 603.2): once for each such creature, however many creatures
/// block it; this creature is one while it has menace. The blocked creature is the trigger's subject.
fn a_creature_you_control_with_menace_becomes_blocked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameBlocked { attacker, .. } if q.controller(*attacker) == me.controller && q.chars(*attacker).has(Keyword::Menace) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Defending player sacrifices a creature of their choice that's blocking it" (CR 508.5, 701.21a): the player the blocked creature
/// attacked chooses among the creatures they control that are blocking that creature as this resolves.
fn defending_player_sacrifices_a_creature_blocking_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    let Some(defending) = g.defending_player(attacker) else { return Ok(()) };
    let blockers = g.creatures_blocking(attacker);
    let theirs = g.permanents_of(defending).into_iter().filter(|id| blockers.contains(id)).collect();
    sacrifice_one_of(g, defending, item.object, 1, theirs).map(drop)
}

/// "Creatures you control with menace get +1/+0 until end of turn" (CR 611.2c): those that have menace as this resolves.
fn creatures_you_control_with_menace_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == you && q.chars(id).has(Keyword::Menace), 1, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BECAME_BLOCKED, a_creature_you_control_with_menace_becomes_blocked),
            defending_player_sacrifices_a_creature_blocking_it,
            "Whenever a creature you control with menace becomes blocked, defending player sacrifices a creature of their choice that's blocking it.",
        ),
        ability(cost("{B}{R}"), creatures_you_control_with_menace_get_plus_one, "{B}{R}: Creatures you control with menace get +1/+0 until end of turn."),
    ],
    ..oracle::LABYRINTH_RAPTOR
};
