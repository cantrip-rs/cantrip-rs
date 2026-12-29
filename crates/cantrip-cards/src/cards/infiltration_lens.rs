use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::effects::may_draw;
use cantrip_oracle as oracle;

static DRAW_TWO: Question = Question::new("Draw", "draw two cards?", "", "Draw two", "Don't draw");

/// "Whenever equipped creature becomes blocked by a creature" (CR 509.3d): the creature this Equipment is attached to is the attacker,
/// once for each creature that blocks it, one that enters the battlefield blocking it included (`Event::becomes_blocked_by`).
fn equipped_creature_becomes_blocked_by_a_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let (blocker, attacker) = event.becomes_blocked_by()?;
    if q.attached_to(asker.source) == Some(attacker) { Fired::about(Target::Object(blocker)) } else { None }
}

/// "You may draw two cards" (CR 121.2b, 121.3): both or neither, asked of the Lens's controller as each trigger resolves.
fn may_draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_draw(g, item.controller, item.object, 2, &DRAW_TWO)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, equipped_creature_becomes_blocked_by_a_creature),
            may_draw_two,
            "Whenever equipped creature becomes blocked by a creature, you may draw two cards.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::INFILTRATION_LENS
};
