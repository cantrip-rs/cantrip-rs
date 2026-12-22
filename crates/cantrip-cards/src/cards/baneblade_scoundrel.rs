use cantrip_api::*;
use cantrip_mechanics::{effects, pump, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn" (CR 509.3c, 611.2c): the
/// creatures blocking it as this resolves, or as it last was if it has left the battlefield (CR 608.2h), all in one instruction.
/// Both faces print it.
fn each_blocker_gets_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blockers = g.creatures_blocking(item.object);
    instruction(g, |g| {
        for blocker in blockers {
            pump(g, item.object, blocker, -1, -1);
        }
    });
    Ok(())
}

const BECOMES_BLOCKED: AbilityDef = triggered(
    when_asked(EventMask::BECAME_BLOCKED, triggers::this_blocks_or_becomes_blocked),
    each_blocker_gets_minus_one,
    "Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn.",
);

/// "Whenever a creature blocking this creature dies" (CR 603.10a, 700.4): a creature that was blocking this one as it last was on
/// the battlefield. The ability is about the player who controlled it then.
fn creature_blocking_this_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.creatures_blocked_by(*old).contains(&source) => triggers::creature_dies(q, source, event),
        _ => None,
    }
}

/// The nightbound face. Nightbound is the core's, read from the card's JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[
        BECOMES_BLOCKED,
        triggered(
            when(EventMask::ZONE_CHANGE, creature_blocking_this_dies),
            effects::that_player_loses_life::<1>,
            "Whenever a creature blocking this creature dies, that creature's controller loses 1 life.",
        ),
    ],
    ..oracle::BANECLAW_MARAUDER
};

/// The daybound face. Daybound is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[BECOMES_BLOCKED],
    back: Some(&BACK),
    ..oracle::BANEBLADE_SCOUNDREL
};
