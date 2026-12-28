use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// The block that fires it: the creature this Equipment is attached to is the attacker that a creature blocks (CR 509.3d). Each
/// blocking creature is its own `Event::Blocks`, and the trigger is about that blocker, so each block gets its own trigger (as
/// Cave Tiger's does for its own creature).
fn equipped_creature_becomes_blocked_by_a_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::Blocks { blocker, attacker, .. } = event else { return None };
    if q.attached_to(asker.source) == Some(*attacker) { Fired::about(Target::Object(*blocker)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, equipped_creature_becomes_blocked_by_a_creature),
            effects::may_draw_two,
            "Whenever equipped creature becomes blocked by a creature, you may draw two cards.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::INFILTRATION_LENS
};
