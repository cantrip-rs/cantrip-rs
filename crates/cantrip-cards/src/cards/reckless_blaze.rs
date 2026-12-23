use cantrip_api::*;
use cantrip_mechanics::{
    delayed, effects,
    triggers::{self, Which},
};
use cantrip_oracle as oracle;

/// "Reckless Blaze deals 5 damage to each creature. Whenever a creature you control dealt damage this way dies this turn, add {R}."
/// (CR 120.3, 603.7b): each creature actually dealt damage is watched until the turn ends, whoever controls it now.
fn five_damage_to_each_creature_and_watch_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dealt = effects::damage_each_creature_dealt(g, item, 5);
    g.end_sentence();
    for creature in dealt {
        delayed::this_turn_watching(g, item, creature);
    }
    Ok(())
}

/// The watched creature dies under the control of the player who cast this, as it last was on the battlefield (CR 603.10a). `me`
/// asks with the watched creature as its source (`delayed::this_turn_watching`).
fn watched_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, Which::A, event, |q, id| id == me.source && q.chars(id).is(CardType::Creature))?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Add {R}": it has an event no mana ability caused, so it uses the stack (CR 605.1b).
fn add_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], five_damage_to_each_creature_and_watch_them),
    delayed: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, watched_creature_you_control_dies),
        add_red,
        "Whenever a creature you control dealt damage this way dies this turn, add {R}.",
    )
    .produces_mana()],
    ..oracle::RECKLESS_BLAZE
};
