use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever The Ninth Doctor becomes untapped during your untap step" (CR 502.3, 701.26b): in the untap step of a turn of its
/// controller's, by the turn-based action or by anything else.
fn becomes_untapped_during_your_untap_step(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let turn = q.state().turn;
    match event {
        Event::Untapped { permanent } if *permanent == me.source && turn.active == me.controller && turn.step() == Step::Untap => Fired::PLAIN,
        _ => None,
    }
}

/// "You get an additional upkeep step after this step" (CR 500.9): nobody has priority in the untap step, so the ability goes on the
/// stack in the step after it and "this step" is the one it resolves in, usually the upkeep step (the ruling).
fn an_additional_upkeep_step(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    g.add_upkeep_step();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNTAPPED, becomes_untapped_during_your_untap_step),
        an_additional_upkeep_step,
        "Into the TARDIS \u{2014} Whenever The Ninth Doctor becomes untapped during your untap step, you get an additional upkeep step after this step.",
    )],
    ..oracle::THE_NINTH_DOCTOR
};
