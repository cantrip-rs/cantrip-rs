use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("DealDamage", "have this creature deal 1 damage to that source's controller?", "A source dealt damage to you or a permanent you control", "Deal damage", "Don't").no_default();

/// "Whenever a source an opponent controls deals damage to you or a permanent you control" (CR 603.2, 120.2): a source an opponent
/// controlled as it dealt the damage, combat or not, to this creature's controller or to a permanent they control. Each of them dealt
/// damage is a trigger of its own (CR 603.2c). The source is the subject ("that source's controller").
fn an_opponents_source_damages_you_or_yours(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, target, amount, controller, .. } = event else { return None };
    let yours = match *target {
        Target::Player(player) => player == me.controller,
        Target::Object(permanent) => q.controller(permanent) == me.controller,
        _ => false,
    };
    if *amount > 0 && yours && q.state().opponents(me.controller).any(|p| p == *controller) {
        Fired::about(Target::Object(*source))
    } else {
        None
    }
}

/// "You may have this creature deal 1 damage to that source's controller": chosen as the ability resolves (CR 608.2d).
fn may_ping_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::ping_subject_controller::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, an_opponents_source_damages_you_or_yours),
        may_ping_its_controller,
        "Whenever a source an opponent controls deals damage to you or a permanent you control, you may have this creature deal 1 damage to that source's controller.",
    )],
    ..oracle::FLAMEBLADE_ANGEL
};
