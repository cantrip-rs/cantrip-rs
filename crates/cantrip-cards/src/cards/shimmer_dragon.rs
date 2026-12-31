use cantrip_api::*;
use cantrip_mechanics::{effects, statics, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "As long as you control four or more artifacts, this creature has hexproof" (CR 613.1f, 604.1, 702.11): itself, while its
/// controller has four or more artifacts as the earlier layers left them.
fn itself_with_four_artifacts(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && statics::artifacts_you_control(view, source) >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::tap_untapped(2, untapped_artifact_you_control),
        effects::draw_a_card,
        "Tap two untapped artifacts you control: Draw a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_four_artifacts,
        statics::have_hexproof,
        "As long as you control four or more artifacts, this creature has hexproof.",
    )],
    ..oracle::SHIMMER_DRAGON
};
