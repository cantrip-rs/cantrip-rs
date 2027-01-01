use cantrip_api::*;
use cantrip_mechanics::tokens::{self, CITIZEN};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const REMOVE: Question = Question::new(
    "RemoveCounters",
    "remove a counter from a creature or planeswalker you control?",
    "If you do, you draw a card and create a 1/1 green and white Citizen creature token",
    "Remove a counter",
    "Don't remove one",
);

/// "You may remove a counter from a creature or planeswalker you control. If you do, draw a card and create a 1/1 green and
/// white Citizen creature token." (CR 122.1, 118.12, 608.2d): a counter of any kind (the ruling), chosen as the ability
/// resolves; with none anywhere nothing is asked.
fn remove_a_counter_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut pools = Vec::new();
    for object in g.permanents_of(you) {
        let chars = g.chars(object);
        if !chars.is(CardType::Creature) && !chars.is(CardType::Planeswalker) {
            continue;
        }
        for kind in CounterKind::ALL {
            if g.obj(object).counters(kind) > 0 && g.can_remove_counters(object, kind) {
                pools.push(CounterPool { object, kind, count: 1 });
            }
        }
    }
    if pools.is_empty() || !effects::ask_may(g, you, item.object, Purpose::Ask(&REMOVE))? {
        return Ok(());
    }
    let Answer::Counters(taken) = g.ask(you, RequestKind::RemoveCounters { source: item.object, pools, total: 1, up_to: false, onto: None })? else { return Ok(()) };
    for (object, kind, n) in taken {
        g.remove_counters(object, kind, n as i32);
    }
    g.end_sentence();
    g.draw(you, 1);
    tokens::create(g, you, &CITIZEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with two shield counters on it." (CR 614.1c, 122.1c)
    enters: Some(effects::enters_with_counters::<{ CounterKind::Shield as usize }, 2>),
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        remove_a_counter_to_draw,
        "Whenever this creature enters or attacks, you may remove a counter from a creature or planeswalker you control. If you do, draw a card and create a 1/1 green and white Citizen creature token.",
    )],
    ..oracle::SANCTUARY_WARDEN
};

pub static EXTRA: &[&CardDef] = &[&CITIZEN];
