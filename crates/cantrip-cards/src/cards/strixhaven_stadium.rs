use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "{T}: Add {C}. Put a point counter on this artifact." (CR 605.1a, 122.1): the counter is part of the mana ability.
fn add_colorless_and_a_point(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::C, 1);
    g.add_counters(asker.source, CounterKind::Point, 1);
    Ok(())
}

/// "Remove a point counter from this artifact." (CR 122.1): none to remove, or a Stadium that has left, does nothing.
fn remove_a_point(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.remove_counters(item.object, CounterKind::Point, 1);
    Ok(())
}

/// "Whenever a creature you control deals combat damage to an opponent" (CR 510.2, 603.2): one trigger for each creature and
/// opponent, that player the subject ("that player", the ruling).
fn your_creature_hits_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
        .filter(|fired| matches!(fired.subject, Target::Player(p) if q.state().opponents(me.controller).any(|o| o == p)))
}

/// "Put a point counter on this artifact. Then if it has ten or more point counters on it, remove them all and that player
/// loses the game." (CR 122.1, 104.3e, 608.2c, 608.2h): the check is made only as this resolves (the ruling), of a Stadium
/// that has left as it last was.
fn add_a_point_and_check_for_ten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Point, 1);
    g.end_sentence();
    let points = g.obj(item.object).counters(CounterKind::Point);
    if points >= 10 {
        g.remove_counters(item.object, CounterKind::Point, points);
        effects::that_player_loses_the_game(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_n(Mana::C, 1).by(add_colorless_and_a_point), "{T}: Add {C}. Put a point counter on this artifact."),
        triggered(
            triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU,
            remove_a_point,
            "Whenever a creature deals combat damage to you, remove a point counter from this artifact.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, your_creature_hits_an_opponent),
            add_a_point_and_check_for_ten,
            "Whenever a creature you control deals combat damage to an opponent, put a point counter on this artifact. Then if it has ten or more point counters on it, remove them all and that player loses the game.",
        ),
    ],
    ..oracle::STRIXHAVEN_STADIUM
};
