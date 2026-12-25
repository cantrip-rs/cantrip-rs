use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{other_artifact_creatures_you_control, plus_pt};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "If you control another artifact creature" (CR 603.4): a permanent other than this one, controlled by the ability's controller,
/// that is an artifact creature as it is now. Asked as the ability would trigger and again as it resolves.
fn control_another_artifact_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller)
        .into_iter()
        .any(|id| id != asker.source && q.chars(id).is(CardType::Artifact) && q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_artifact_creatures_you_control,
        plus_pt::<1, 1>,
        "Other artifact creatures you control get +1/+1.",
    )],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        |g, item| effects::draw(g, item, 1),
        "Whenever Iron Man attacks, if you control another artifact creature, draw a card.",
    )
    .condition(control_another_artifact_creature)],
    ..oracle::IRON_MAN_MODERN_MARVEL
};
