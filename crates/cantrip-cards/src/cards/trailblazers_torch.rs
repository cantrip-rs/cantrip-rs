use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::effects::take_the_initiative;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

/// "Whenever equipped creature becomes blocked" (CR 509.1h, 603.2): the transition of the creature this Equipment is attached to,
/// once per block however many creatures block it. The creature is the subject.
fn equipped_creature_becomes_blocked(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameBlocked { attacker } if q.attached_to(source) == Some(*attacker) => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "It deals 2 damage to each creature blocking it" (CR 120.2, 120.3): the equipped creature is the source of one simultaneous
/// damage event to each creature still blocking it when this resolves (CR 509.1g), not as the trigger went on the stack.
fn two_damage_to_each_blocker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let hits: Vec<(ObjectId, Target, u32)> =
        g.state().blocks.iter().filter(|b| b.attacker == creature).map(|b| (creature, Target::Object(b.blocker), 2)).collect();
    if !hits.is_empty() {
        g.damage_together(&hits);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, take_the_initiative, "When this Equipment enters, you take the initiative."),
        triggered(
            when(EventMask::BECAME_BLOCKED, equipped_creature_becomes_blocked),
            two_damage_to_each_blocker,
            "Whenever equipped creature becomes blocked, it deals 2 damage to each creature blocking it.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::TRAILBLAZERS_TORCH
};

pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
