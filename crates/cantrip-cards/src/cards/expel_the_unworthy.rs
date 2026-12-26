use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature with mana value 3 or less", or any creature when the spell was kicked: judged by the kicker announced
/// before the target is chosen, and again as it resolves (CR 601.2b-c, 608.2b).
fn creature_with_mana_value_at_most_three_unless_kicked(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.obj(asker.source).kicked > 0 || q.mana_value(id) <= 3)
}

/// "Exile the chosen creature, then its controller gains life equal to its mana value": both the controller and the mana value are
/// the creature's as it last existed on the battlefield (CR 608.2h), so they are read before the exile.
fn exile_and_gain_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(creature) as i32;
    let controller = g.controller(creature);
    g.exile(creature);
    g.gain_life(controller, mana_value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{W}")),
    spell: spell(&[target(creature_with_mana_value_at_most_three_unless_kicked)], exile_and_gain_mana_value),
    late_targets: true,
    ..oracle::EXPEL_THE_UNWORTHY
};
