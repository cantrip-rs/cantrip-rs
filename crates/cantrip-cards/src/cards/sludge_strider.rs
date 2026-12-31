use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

const PAY_TO_DRAIN: Question = Question::new(
    "SludgeDrain",
    "pay {cost} to make target player lose 1 life and you gain 1 life?",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// "Whenever another artifact you control enters or leaves the battlefield" (CR 603.6a, 603.6c, 603.10a): an artifact that enters
/// under your control, or one you controlled as it left the battlefield, looked back on as it last was. The source itself is never
/// "another" artifact, even as it enters.
fn another_artifact_you_control_enters_or_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, new, from, to, .. } => {
            let entered = to.is(ZoneKind::Battlefield)
                && *new != me.source
                && q.controller(*new) == me.controller
                && q.chars(*new).is(CardType::Artifact);
            let left = from.is(ZoneKind::Battlefield)
                && *old != me.source
                && q.obj(*old).controller == me.controller
                && q.chars(*old).is(CardType::Artifact);
            if entered || left { Fired::PLAIN } else { None }
        }
        _ => None,
    }
}

/// "You may pay {1}. If you do, target player loses 1 life and you gain 1 life" (CR 608.2d, 118.12, 119.3): the controller is asked
/// as the ability resolves; nothing happens if the target is no longer legal (CR 608.2b).
fn may_pay_to_drain_target_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_TO_DRAIN)? {
        g.lose_life(player, 1);
        g.gain_life(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_artifact_you_control_enters_or_leaves),
        may_pay_to_drain_target_player,
        "Whenever another artifact you control enters or leaves the battlefield, you may pay {1}. If you do, target player loses 1 life and you gain 1 life.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::SLUDGE_STRIDER
};
