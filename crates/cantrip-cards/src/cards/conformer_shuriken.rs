use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::grant_delayed_ability;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

const GRANTED: &str = "Whenever this creature attacks, tap target creature defending player controls. If that creature has greater power than this creature, put a number of +1/+1 counters on this creature equal to the difference.";

/// The granted ability (CR 608.2c, 608.2h): tap the target, then, if it has greater power than the attacker (both as they are
/// after the tap, the attacker's as it last existed once it has left), put the difference in +1/+1 counters on the attacker;
/// one that has left gets none (CR 400.7). An illegal target stops the whole ability (CR 608.2b).
fn tap_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    g.end_sentence();
    let difference = targets::power_or_last_known(g, creature) - targets::power_or_last_known(g, item.object);
    if difference > 0 {
        g.add_counters(item.object, CounterKind::PlusOne, difference);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    delayed: &[triggered(triggers::THIS_ATTACKS_SUBJECT, tap_and_grow, GRANTED).targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        grant_delayed_ability,
        "Equipped creature has \"Whenever this creature attacks, tap target creature defending player controls. If that creature has greater power than this creature, put a number of +1/+1 counters on this creature equal to the difference.\"",
    )],
    ..oracle::CONFORMER_SHURIKEN
};
