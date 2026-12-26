use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_mechanics::{damage_target, history, targets, triggers};
use cantrip_oracle as oracle;

/// "As long as an artifact entered the battlefield under your control this turn, creatures you control get +2/+2" (CR 613.4c, 603.6a):
/// the condition is read as the layers are applied, from the turn's history.
fn your_creatures_while_an_artifact_entered(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && history::artifact_entered_under_control_this_turn(q.history(), q.controller(source))
}

/// "Sentinel Sarah Lyons deals damage equal to the number of artifacts you control to target player" (CR 120.3): the number is
/// counted as the ability resolves, and the damage comes from Sarah.
fn damage_equal_to_artifacts_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts = cantrip_mechanics::artifacts_you_control(g, item.controller) as u32;
    damage_target(g, item, 0, artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        damage_equal_to_artifacts_you_control,
        "Whenever Sentinel Sarah Lyons and at least two other creatures attack, Sentinel Sarah Lyons deals damage equal to the number of artifacts you control to target player.",
    )
    .targets(&[targets::PLAYER])],
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures_while_an_artifact_entered,
        plus_pt::<2, 2>,
        "As long as an artifact entered the battlefield under your control this turn, creatures you control get +2/+2.",
    )],
    ..oracle::SENTINEL_SARAH_LYONS
};
