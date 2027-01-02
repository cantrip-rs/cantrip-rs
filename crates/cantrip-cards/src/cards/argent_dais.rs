use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever two or more creatures attack" (CR 508.3, 603.2c): one declaration of attackers, whoever's.
fn two_or_more_creatures_attack(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { count, .. } if *count >= 2 => Fired::PLAIN,
        _ => None,
    }
}

/// "Exile another target nonland permanent. Its controller draws two cards." (CR 608.2c, 608.2h): the controller it had as it
/// last existed there. With the target illegal the ability doesn't resolve and nobody draws (CR 608.2b, the ruling).
fn exile_then_its_controller_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    g.exile(permanent);
    g.end_sentence();
    g.draw(controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Oil as usize }, 2>),
    abilities: &[
        triggered(
            when(EventMask::ATTACKERS_DECLARED, two_or_more_creatures_attack),
            effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>,
            "Whenever two or more creatures attack, put an oil counter on this artifact.",
        ),
        ability(
            cost("{2}, {T}").and(remove_counters(CounterKind::Oil, 2)),
            exile_then_its_controller_draws,
            "{2}, {T}, Remove two oil counters from this artifact: Exile another target nonland permanent. Its controller draws two cards.",
        )
        .targets(&[target(targets::other_nonland_permanent_filter)]),
    ],
    ..oracle::ARGENT_DAIS
};
