use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Affinity for tokens" (CR 702.41a): one less for each token you control.
fn for_tokens(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(q.permanents_of(player).into_iter().filter(|&id| q.obj(id).token).count() as u32)
}

/// "Whenever a token you control enters, tap target nonland permanent an opponent controls. It doesn't untap during its controller's
/// next untap step." (CR 603.1, 701.26a, 502.3): the target is chosen as the ability goes on the stack, and the tapped permanent is
/// kept tapped through its controller's next untap step.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[for_tokens],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::token_you_control_enters),
        effects::tap_and_keep_tapped,
        "Whenever a token you control enters, tap target nonland permanent an opponent controls. It doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    ..oracle::JUNK_WINDER
};
