use cantrip_api::*;
use cantrip_mechanics::{counter_target, targets};
use cantrip_oracle as oracle;

/// "Target spell you don't control" (CR 115.1, 109.5): a spell on the stack controlled by anyone but this spell's controller.
fn spell_you_dont_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

/// "Counter target spell you don't control." Overloaded (CR 702.96a), counter each spell you don't control: those on the stack as
/// this resolves, all at once, so a "one or more" ability triggers once (CR 603.2c). A spell that can't be countered stays (CR 101.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.way == WAY_OVERLOAD {
        let spells: Vec<(ObjectId, usize)> = g
            .state()
            .stack
            .iter()
            .enumerate()
            .filter(|(_, i)| i.kind == StackKind::Spell && i.controller != item.controller)
            .map(|(at, i)| (i.object, at))
            .collect();
        g.counter_items(&spells);
    } else {
        counter_target(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_you_dont_control)], effect),
    overload: Some(mana("{1}{U}{U}{R}")),
    ..oracle::COUNTERFLUX
};
