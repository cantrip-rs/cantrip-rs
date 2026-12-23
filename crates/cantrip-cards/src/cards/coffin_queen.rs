use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, triggers};
use cantrip_oracle as oracle;

/// "{2}{B}, {T}: Put target creature card from a graveyard onto the battlefield under your control. When this creature
/// becomes untapped or you lose control of this creature, exile that creature." The creature card enters under its
/// controller's control (CR 400.7), and the delayed triggered ability watches Coffin Queen as the object the ability came
/// from (CR 603.7a, 603.7b): it is set up whatever the card was, and one that left the battlefield before this resolved
/// never triggers it, as the rulings say.
fn reanimate_and_watch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    g.delayed_trigger_about(
        DelayedWhen::WhenEvent,
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        &[creature],
    );
    Ok(())
}

/// "When this creature becomes untapped or you lose control of this creature" (CR 603.2, 603.6c, 701.26b): the next time
/// Coffin Queen becomes untapped, or its controller loses control of it (CR 613.1b), leaving the battlefield included
/// (`triggers::you_lose_control_of_this`), whichever comes first, and only once.
fn untaps_or_you_lose_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Untapped { permanent } if *permanent == me.source => Fired::PLAIN,
        _ => triggers::you_lose_control_of_this(q, me, event),
    }
}

pub static CARD: CardDef = CardDef {
    // "You may choose not to untap this creature during your untap step." (CR 502.3)
    may_not_untap: true,
    abilities: &[ability(
        cost("{2}{B}").and(TAP),
        reanimate_and_watch,
        "{2}{B}, {T}: Put target creature card from a graveyard onto the battlefield under your control. When this creature becomes untapped or you lose control of this creature, exile that creature.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    delayed: &[triggered(
        when_asked(
            EventMask(EventMask::CONTROL_CHANGED.0 | EventMask::ZONE_CHANGE.0 | EventMask::UNTAPPED.0),
            untaps_or_you_lose_control,
        ),
        delayed::exile_subject,
        "When this creature becomes untapped or you lose control of this creature, exile that creature.",
    )],
    ..oracle::COFFIN_QUEEN
};
