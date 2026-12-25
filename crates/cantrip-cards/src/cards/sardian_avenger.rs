use cantrip_api::*;
use cantrip_mechanics::{pump, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "The number of artifacts your opponents control": the artifact permanents on the battlefield whose controller is
/// an opponent of `player`, read as they are now (CR 608.2h).
fn artifacts_your_opponents_control(q: &dyn Query, player: PlayerId) -> i32 {
    q.state()
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) != player && q.chars(id).is(CardType::Artifact))
        .count() as i32
}

/// "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of artifacts your opponents control"
/// (CR 608.2h): X is counted on resolution.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = artifacts_your_opponents_control(g, item.controller);
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

/// "Whenever an artifact an opponent controls is put into a graveyard from the battlefield" (CR 603.10a): looked back on, the
/// artifact as it last was on the battlefield, under the controller it last had. The trigger is about that opponent.
fn opponents_artifact_goes_to_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && q.chars(*old).is(CardType::Artifact) && q.obj(*old).controller != me.controller =>
        {
            Fired::about(Target::Player(q.obj(*old).controller))
        }
        _ => None,
    }
}

/// "This creature deals 1 damage to that player" (CR 120.3): the player the trigger is about, the one whose artifact left.
fn deal_one_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.damage(item.object, Target::Player(player), 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            grow,
            "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of artifacts your opponents control.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, opponents_artifact_goes_to_graveyard),
            deal_one_to_that_player,
            "Whenever an artifact an opponent controls is put into a graveyard from the battlefield, this creature deals 1 damage to that player.",
        ),
    ],
    ..oracle::SARDIAN_AVENGER
};
