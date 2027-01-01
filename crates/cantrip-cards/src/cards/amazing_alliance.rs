use cantrip_api::*;
use cantrip_mechanics::statics::CREATURES_YOU_CONTROL_GET_PLUS_ONE;
use cantrip_oracle as oracle;

/// "Whenever you attack with one or more legendary creatures" (CR 508.1m, 603.2c): a legendary creature its controller declares
/// as an attacker; `once_per_batch` makes the declaration one trigger.
fn a_legendary_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && q.chars(*attacker).supertypes.legendary => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "You gain that much life" (CR 119.3, 608.2h): one life for each legendary creature of the declaration that triggered it, one
/// that has left the battlefield since among them; an attacker that is not legendary is not counted.
fn gain_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let many = g.event_objects(item).len() as i32;
    g.gain_life(item.controller, many);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[CREATURES_YOU_CONTROL_GET_PLUS_ONE],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, a_legendary_creature_you_control_attacks),
        gain_that_much_life,
        "Whenever you attack with one or more legendary creatures, you gain that much life.",
    )
    .once_per_batch()],
    ..oracle::AMAZING_ALLIANCE
};
