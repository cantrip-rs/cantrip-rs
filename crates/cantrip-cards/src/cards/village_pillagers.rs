use cantrip_api::*;
use cantrip_mechanics::triggers::{self, THIS_ENTERS};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 1 damage to each creature your opponents control." (CR 608.2c, 120.2): Wither makes the
/// damage -1/-1 counters, as it does for every damage this creature deals.
fn one_damage_to_each_opponent_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_opponents_control(g, item, 1);
    Ok(())
}

/// "Whenever a creature an opponent controls with a counter on it dies" (CR 700.4, 603.10a, 122.1): one that had a counter of any
/// kind on it as it last was on the battlefield. Each creature triggers it once.
fn opponents_creature_with_a_counter_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).counter_array().iter().any(|&n| n != 0) => {
            triggers::creature_an_opponent_controls_dies(q, me, event)
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, one_damage_to_each_opponent_creature, "When this creature enters, it deals 1 damage to each creature your opponents control."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, opponents_creature_with_a_counter_dies),
            |g, item| tokens::create_tapped_treasure(g, item.controller),
            "Whenever a creature an opponent controls with a counter on it dies, you create a tapped Treasure token.",
        ),
    ],
    ..oracle::VILLAGE_PILLAGERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
