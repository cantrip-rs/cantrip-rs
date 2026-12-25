use cantrip_api::*;
use cantrip_mechanics::{effects, fight, manifest, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a permanent you control is turned face up, if it's a creature" (CR 708.8, 603.4): the permanent turned up, a creature
/// now that it shows its own face; the trigger is about it.
fn creature_you_control_turned_face_up(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::permanent_you_control_turned_face_up(q, me, event).filter(|fired| matches!(fired.subject, Target::Object(id) if q.chars(id).is(CardType::Creature)))
}

const FIGHT: Question = Question::new("Fight", "have that creature fight the target?", "", "Fight", "Don't fight");

/// "You may have it fight target creature you don't control" (CR 701.14a, 603.4, 608.2d): asked as the ability resolves, while the
/// permanent is still a creature on the battlefield.
fn may_have_it_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(it) = item.subject else { return Ok(()) };
    if g.is_on_battlefield(it) && g.chars(it).is(CardType::Creature) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&FIGHT))? {
        fight::that_creature_fights_first_target(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, manifest::controller_manifests, "When this creature enters, manifest the top card of your library."),
        triggered(
            when_asked(EventMask::TURNED_FACE_UP, creature_you_control_turned_face_up),
            may_have_it_fight,
            "Whenever a permanent you control is turned face up, if it's a creature, you may have it fight target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
    ],
    ..oracle::TEMUR_WAR_SHAMAN
};
