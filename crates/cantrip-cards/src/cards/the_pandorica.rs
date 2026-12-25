use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Untap another target nonland permanent, then it phases out. It can't phase in for as long as The Pandorica remains tapped.
/// When The Pandorica becomes untapped or leaves the battlefield, that permanent phases in." (CR 702.26, 611.2b, 603.7): if The
/// Pandorica is untapped or gone by now, the permanent still phases out but nothing keeps it from phasing in as usual (CR 502.1).
fn seal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.untap(permanent);
    // The effect is put on it while it is still here to be given one.
    instruction(g, |g| {
        g.add_effect(item.object, permanent, EffectKind::CantPhaseIn, Duration::WhileSourceTapped);
        g.phase_out(&[permanent]);
    });
    // With no subject of its own, a "when [event]" ability watches its source (`Delayed::watched`): The Pandorica.
    g.delayed_trigger_about(DelayedWhen::WhenEvent, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), &[permanent]);
    Ok(())
}

/// "When The Pandorica becomes untapped or leaves the battlefield" (CR 603.7b, 701.26b, 603.6c): whichever comes first, once.
fn untaps_or_leaves(q: &dyn Query, pandorica: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Untapped { permanent } if *permanent == pandorica => Fired::PLAIN,
        _ => triggers::this_leaves(q, pandorica, event),
    }
}

fn it_phases_in(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sealed = g.event_objects(item).to_vec();
    g.phase_in_and_out(&sealed, &[]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "You may choose not to untap The Pandorica during your untap step." (CR 502.3)
    may_not_untap: true,
    abilities: &[ability(
        cost("{1}{W}").and(TAP),
        seal,
        "{1}{W}, {T}: Untap another target nonland permanent, then it phases out. It can't phase in for as long as The Pandorica remains tapped. When The Pandorica becomes untapped or leaves the battlefield, that permanent phases in. Activate only as a sorcery.",
    )
    .targets(&[target(targets::other_nonland_permanent_filter)])
    .sorcery_speed()],
    delayed: &[triggered(
        when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::UNTAPPED.0), untaps_or_leaves),
        it_phases_in,
        "When The Pandorica becomes untapped or leaves the battlefield, that permanent phases in.",
    )],
    ..oracle::THE_PANDORICA
};
