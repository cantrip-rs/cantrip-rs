use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "At end of combat, if this Vehicle attacked or blocked this combat, put a velocity counter on it. Then if it has two or more
/// velocity counters on it, sacrifice it and draw two cards" (CR 603.4, 122.1, 701.21a). The second "if" is
/// asked as the ability resolves, of the counters the first half left. A Vehicle that has left the battlefield gets no counter, and is
/// asked about as it last existed there (CR 608.2h): with two counters then, the two cards are drawn though nothing is sacrificed (the
/// ruling).
fn velocity_then_sacrifice_for_two_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_self::<{ CounterKind::Velocity as usize }, 1>(g, item)?;
    if g.obj(item.object).counters(CounterKind::Velocity) >= 2 {
        g.sacrifice(item.controller, &[item.object]);
        effects::draw(g, item, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::END_OF_COMBAT,
            velocity_then_sacrifice_for_two_cards,
            "At end of combat, if this Vehicle attacked or blocked this combat, put a velocity counter on it. Then if it has two or more velocity counters on it, sacrifice it and draw two cards.",
        )
        .condition(history::attacked_or_blocked_this_combat),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::DAREDEVIL_DRAGSTER
};
