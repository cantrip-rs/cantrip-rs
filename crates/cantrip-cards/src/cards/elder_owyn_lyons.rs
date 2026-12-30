use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

const WARD_1: &str = "Ward {1} (Whenever an artifact you control becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)";

/// "Artifacts you control" (CR 613.1f, layer 6): an artifact, as the layers before make it, controlled by this static's controller.
fn artifacts_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Artifact) && q.controller(affected) == q.controller(source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_DIES,
        effects::return_first_target_to_hand,
        "When Elder Owyn Lyons enters or dies, return target artifact card from your graveyard to your hand.",
    )
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[triggers::ward::<1>(WARD_1)],
    statics: &[static_ability(Layer::Ability, artifacts_you_control, statics::grant_delayed_ability, "Artifacts you control have ward {1}.")],
    ..oracle::ELDER_OWYN_LYONS
};
