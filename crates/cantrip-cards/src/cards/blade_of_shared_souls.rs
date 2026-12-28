use cantrip_api::*;
use cantrip_mechanics::attach::{equip, source_remains_attached_to_it};
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::triggers::THIS_BECOMES_ATTACHED_TO_A_CREATURE;
use cantrip_mechanics::{for_mirrodin, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Copy", "have the equipped creature become a copy of the targeted creature?", "For as long as this Equipment remains attached to it", "Become a copy", "Keep current form");

/// "For as long as this Equipment remains attached to it, you may have that creature become a copy of another target creature
/// you control" (CR 707.2, 611.2b): the target's copiable values as this resolves. Once the Equipment is no longer attached to
/// that creature the duration is over before it begins, so nothing is asked and nothing happens (CR 611.2b).
fn may_become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let Some(other) = targets::object(g, item, 0) else { return Ok(()) };
    if g.attached_to(item.object) == Some(creature) && ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        let values = g.copiable_values(other);
        g.become_copy(item.object, creature, values, values, Duration::AsLongAs(g.card_id(&CARD), 0));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        for_mirrodin::TRIGGER,
        triggered(
            THIS_BECOMES_ATTACHED_TO_A_CREATURE,
            may_become_a_copy,
            "Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains attached to it, you may have that creature become a copy of another target creature you control.",
        )
        .targets(&[target(targets::creature_you_control_other_than_that_creature)]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    lasting: &[Lasting { text: "{source} remains attached to it", holds: source_remains_attached_to_it }],
    ..oracle::BLADE_OF_SHARED_SOULS
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
