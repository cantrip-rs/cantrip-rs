use cantrip_api::*;
use cantrip_mechanics::triggers::is_historic;
use cantrip_oracle as oracle;

/// "a historic permanent you control enters": an artifact, a legendary permanent or a Saga (CR 700.6) entering under this
/// permanent's controller, as it would exist on the battlefield (CR 614.12).
fn historic_permanent_you_control_enters(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    z.to.is(ZoneKind::Battlefield) && z.controller == asker.controller && is_historic(q, z.object)
}

/// "it becomes a 7/7 Dinosaur creature in addition to its other types."
const DINOSAUR: EntersAs = EntersAs {
    adds_types: TypeSet::of(&[CardType::Creature]),
    subtypes: &[Subtype::Dinosaur],
    power_toughness: Some((7, 7)),
    ..EntersAs::NONE
};

/// "As a historic permanent you control enters, it becomes a 7/7 Dinosaur creature in addition to its other types." It enters as one
/// (CR 614.1c), and is one for as long as it is on the battlefield, whatever becomes of this permanent (CR 611.2a).
pub static CARD: CardDef = CardDef {
    replacements: &[enters_as_replacement(
        historic_permanent_you_control_enters,
        &DINOSAUR,
        "becomes a 7/7 Dinosaur creature in addition to its other types",
    )],
    ..oracle::DISPLACED_DINOSAURS
};
