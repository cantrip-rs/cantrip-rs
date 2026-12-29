use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CopyAbility", "copy that triggered ability?", "You may choose new targets for the copy", "Copy it", "Don't copy");

/// "Whenever a creature entering under an opponent's control causes a triggered ability of that creature to trigger" (CR 603.2, 603.3b,
/// 603.6a): an ability of the creature that entered, set off by its own entering, once it is put on the stack, about it there (to copy
/// it, CR 707.10). An ability of another permanent the creature's entering set off is none of these, nor is one of the creature set off
/// by anything else (the rulings). One removed as it was put on the stack for want of a legal target (CR 603.3d) still triggered, with
/// nothing to copy.
fn opponents_entering_creature_causes_its_ability_to_trigger(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::TriggerOnStack { source, serial, cause: Some(cause), .. } = *event else { return None };
    let theirs = q.state().opponents(me.controller).any(|p| p == q.controller(source)) && q.chars(source).is(CardType::Creature);
    if !cause.entering || !cause.about_source || !theirs {
        return None;
    }
    match serial {
        Some(serial) => Fired::about(Target::Ability(serial)),
        None => Fired::PLAIN,
    }
}

/// "You may copy that ability. You may choose new targets for the copy." (CR 707.10, 707.10c): the copy is this ability's controller's,
/// and resolves first; the ability is copied as it last was if it has left the stack. With nothing to copy it is not offered.
fn may_copy_that_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.subject != Target::None && ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.copy_ability(item.subject, item.controller, true)?;
    }
    Ok(())
}

/// Flash is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2}"),
        triggered(
            when_asked(EventMask::TRIGGER_ON_STACK, opponents_entering_creature_causes_its_ability_to_trigger),
            may_copy_that_ability,
            "Probing Telepathy \u{2014} Whenever a creature entering under an opponent's control causes a triggered ability of that creature to trigger, you may copy that ability. You may choose new targets for the copy.",
        ),
    ],
    ..oracle::ABOLETH_SPAWN
};
