use cantrip_api::*;
use cantrip_mechanics::{protection, targets};
use cantrip_oracle as oracle;

/// "Creature or planeswalker you control" (CR 115.1, 109.5).
fn creature_or_planeswalker_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_OR_PLANESWALKER.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "Target creature or planeswalker you control gains protection from colorless or from the color of your choice until end of turn. If
/// it's a creature, put a +1/+1 counter on it." (CR 702.16a, 608.2c): whether it is a creature is read as the spell resolves; nothing
/// happens with the target gone (CR 608.2b).
fn intervene(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    protection::gain_from_colorless_or_chosen_color_until_end_of_turn(g, item, permanent)?;
    g.end_sentence();
    if g.chars(permanent).is(CardType::Creature) {
        g.add_counters(permanent, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_or_planeswalker_you_control)], intervene),
    ..oracle::ANGELIC_INTERVENTION
};
