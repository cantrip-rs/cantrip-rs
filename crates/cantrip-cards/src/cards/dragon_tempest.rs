use cantrip_api::*;
use cantrip_mechanics::triggers::{self, DRAGON_YOU_CONTROL_ENTERS};
use cantrip_mechanics::{effects, haste_until_end_of_turn, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with flying enters" (CR 603.6a, 702.9): a creature under your control as it entered, this
/// one included, that has flying as it entered (the layers give it), about that creature.
fn creature_you_control_with_flying_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_enters(q, me, event)?;
    let Event::ZoneChange { new, .. } = event else { return None };
    q.chars(*new).has(Keyword::Flying).then_some(fired)
}

/// "It gains haste until end of turn." (CR 611.2a, 514.2): the creature that entered; if it has left the battlefield by now it
/// is a new object (CR 400.7), and nothing gains haste.
fn hasten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    haste_until_end_of_turn(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_you_control_with_flying_enters),
            hasten,
            "Whenever a creature you control with flying enters, it gains haste until end of turn.",
        ),
        triggered(
            DRAGON_YOU_CONTROL_ENTERS,
            effects::subject_deals_damage_equal_to_dragons_you_control_to_target,
            "Whenever a Dragon you control enters, it deals X damage to any target, where X is the number of Dragons you control.",
        )
        .targets(&[targets::ANY.labelled("Any target for the Dragon to deal damage to")]),
    ],
    ..oracle::DRAGON_TEMPEST
};
