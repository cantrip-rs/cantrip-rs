use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a permanent entering causes a triggered ability to trigger" (CR 603.2, 603.6a): any ability a permanent's entering set off,
/// whoever controls it, its own or another's, and each additional time it triggers (CR 603.2d). Not one that triggered because another
/// ability did, as this one does, nor a state trigger (CR 603.8), nor one whose trigger event is the creation of a token (CR 701.7a) or
/// a counter the permanent enters with, as a Saga's first chapter's is (CR 715.2b; `Triggering::entering`). It carries that ability and
/// what ward's payment reads: who controls it, and its source.
fn entering_causes_an_ability_to_trigger(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::AbilityTriggered { source, controller, serial, cause, .. } if cause.entering != EnteringCause::No => {
            Some(Fired { subject: Target::Ability(serial), data: [u32::from(controller.0), source.0] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ABILITY_TRIGGERED, entering_causes_an_ability_to_trigger),
        triggers::counter_that_spell_or_ability_unless_its_controller_pays::<2>,
        "Whenever a permanent entering causes a triggered ability to trigger, counter that ability unless its controller pays {2}.",
    )],
    ..oracle::STRICT_PROCTOR
};
