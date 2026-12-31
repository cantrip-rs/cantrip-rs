use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::Which;
use cantrip_oracle as oracle;

/// "Whenever this creature or another nontoken artifact you control is put into a graveyard from the battlefield or is put into exile
/// from the battlefield" (CR 700.4, 603.10a, 700.7): this creature whatever it is at the time (`Which::ThisOrAnother` admits the source
/// without asking), or another nontoken artifact that was its controller's on the battlefield, as it last was there. Both graveyard
/// and exile count, so this matcher reads the zone change itself rather than `dying`, which covers the graveyard alone.
fn this_or_another_nontoken_artifact_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield)
                && (to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Exile))
                && Which::ThisOrAnother.admits(me.source, *old, || {
                    !q.obj(*old).token && q.chars(*old).is(CardType::Artifact) && q.controller(*old) == me.controller
                }) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Target opponent loses 1 life and you gain 1 life" (CR 119.3): the opponent is the target chosen with `targets::OPPONENT`, and you are
/// the ability's controller.
fn target_opponent_loses_1_life_and_you_gain_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    g.lose_life(opponent, 1);
    g.gain_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_artifact_you_control_leaves),
        target_opponent_loses_1_life_and_you_gain_1,
        "Harbinger of Despair — Whenever this creature or another nontoken artifact you control is put into a graveyard from the battlefield or is put into exile from the battlefield, target opponent loses 1 life and you gain 1 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::PSYCHOMANCER
};
