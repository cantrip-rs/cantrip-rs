use cantrip_api::*;
use cantrip_mechanics::{delayed, tokens};
use cantrip_oracle as oracle;

/// "This creature can't be blocked by artifact creatures" (CR 604.1, 509.1b): a blocker that is both an artifact and a
/// creature can't be declared as blocking it.
fn cant_be_blocked_by_artifact_creatures(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    let chars = q.chars(blocker);
    !(attacker == source && chars.is(CardType::Artifact) && chars.is(CardType::Creature))
}

/// "Whenever this creature becomes blocked by a creature" (CR 509.1h, 603.2): one `Blocks` event for each creature that blocks
/// this creature as the attacker, the blocking creature being the subject.
fn becomes_blocked_by_a_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, attacker, .. } if *attacker == asker.source && q.chars(*blocker).is(CardType::Creature) => {
            Fired::about(Target::Object(*blocker))
        }
        _ => None,
    }
}

/// "That creature's controller sacrifices it at end of combat" (CR 603.7): sets up delayed ability 0 about the blocking creature.
fn sacrifice_blocker_at_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_end_of_combat(g, item, 0, item.subject);
    Ok(())
}

/// The delayed ability: the blocking creature's controller, as it is at resolution, sacrifices it. "If the player does" makes the
/// Wall only when something was sacrificed (CR 608.2c); a creature that has left the battlefield is not sacrificed (CR 400.7).
fn that_creatures_controller_sacrifices_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(blocker) = item.subject else { return Ok(()) };
    let player = g.controller(blocker);
    if !g.sacrifice(player, &[blocker]).is_empty() {
        tokens::create(g, player, &tokens::WALL_0_2_ARTIFACT_DEFENDER, 1)?;
    }
    Ok(())
}

const SACRIFICE_AT_END_OF_COMBAT: AbilityDef = delayed_trigger(
    that_creatures_controller_sacrifices_it,
    "That creature's controller sacrifices it at end of combat. If the player does, they create a 0/2 colorless Wall artifact creature token with defender.",
);

pub static EXTRA: &[&CardDef] = &[&tokens::WALL_0_2_ARTIFACT_DEFENDER];

pub static CARD: CardDef = CardDef {
    block_rules: &[cant_be_blocked_by_artifact_creatures],
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, becomes_blocked_by_a_creature),
        sacrifice_blocker_at_end_of_combat,
        "Whenever this creature becomes blocked by a creature, that creature's controller sacrifices it at end of combat. If the player does, they create a 0/2 colorless Wall artifact creature token with defender.",
    )],
    delayed: &[SACRIFICE_AT_END_OF_COMBAT],
    ..oracle::BASALT_GOLEM
};
