use cantrip_api::*;
use cantrip_mechanics::statics::entering;
use cantrip_oracle as oracle;

/// "A legendary ... [or] an artifact" (CR 205.4a, 301).
fn legendary_or_artifact(q: &dyn Query, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.supertypes.legendary || chars.is(CardType::Artifact)
}

/// "You may cast legendary spells and artifact spells as though they had flash" (CR 601.3b, 702.8a): its controller's spells,
/// each judged as the spell that would be cast (CR 601.3e). A land is never cast (CR 305.1).
fn legendary_or_artifact_spell_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && legendary_or_artifact(q, spell)
}

/// "If a legendary permanent or an artifact entering or leaving the battlefield causes a triggered ability of a permanent you
/// control to trigger, that ability triggers an additional time." (CR 603.2d, 603.6a, 603.10a): the permanent judged as it is on
/// the battlefield when it enters, and as it last existed there when it leaves, whoever controls it (the rulings). An ability that
/// triggers on the sacrifice that made it leave is not caused by the leaving (CR 701.21a), nor is the ability of the card that
/// triggers from where it arrived.
fn legendary_or_artifact_entering_or_leaving(q: &dyn Query, asker: &Asker, event: &Event, triggering: &Triggering) -> bool {
    if !triggering.of_a_permanent_controlled_by(asker.controller) {
        return false;
    }
    if entering(event).is_some_and(|permanent| legendary_or_artifact(q, permanent)) {
        return true;
    }
    match *event {
        Event::ZoneChange { old, new, from, .. } if from.is(ZoneKind::Battlefield) => {
            legendary_or_artifact(q, old) && triggering.source != new && !triggering.on_sacrifice(event)
        }
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[legendary_or_artifact_spell_you_cast],
    additional_triggers: &[legendary_or_artifact_entering_or_leaving],
    ..oracle::GANDALF_THE_WHITE
};
