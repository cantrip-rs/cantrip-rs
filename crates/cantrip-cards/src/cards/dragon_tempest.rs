use cantrip_api::*;
use cantrip_mechanics::triggers::{self, DRAGON_YOU_CONTROL_ENTERS};
use cantrip_mechanics::{haste_until_end_of_turn, permanents_with_subtype_you_control, targets};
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

/// "It deals X damage to any target, where X is the number of Dragons you control." (CR 120.3, 608.2h): the Dragon that
/// entered is the source of the damage, even if it has left the battlefield by now, as it last existed there (the 2017-11-17
/// ruling); X counts the Dragons you control as the ability resolves (ruling), so a Dragon that has left is not counted,
/// Dragon read through Dragon Tempest's words (CR 612).
fn dragon_breathes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dragon) = item.subject else { return Ok(()) };
    let subtype = g.words(item.object).subtype(Subtype::Dragon);
    let dragons = permanents_with_subtype_you_control(g, item.controller, subtype) as u32;
    g.damage(dragon, item.target(0), dragons);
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
            dragon_breathes,
            "Whenever a Dragon you control enters, it deals X damage to any target, where X is the number of Dragons you control.",
        )
        .targets(&[targets::ANY.labelled("Any target for the Dragon to deal damage to")]),
    ],
    ..oracle::DRAGON_TEMPEST
};
