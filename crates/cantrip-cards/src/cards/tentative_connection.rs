use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {3} less to cast if you control a creature with menace." (CR 601.2f, 118.7a): judged as the total cost is
/// determined; generic mana only. A creature you control with menace (CR 702.111) on the battlefield counts.
fn less_if_you_control_menace(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let menace = q.permanents_of(player).into_iter().any(|p| q.chars(p).is(CardType::Creature) && q.chars(p).has(Keyword::Menace));
    if menace { CostDelta::less(3) } else { CostDelta::NONE }
}

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn." (CR 613.1b, 611.2a,
/// 702.10): the shared Act of Treason effect. Nothing at all if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::gain_control_untap_haste_until_end_of_turn),
    own_cost_changes: &[less_if_you_control_menace],
    ..oracle::TENTATIVE_CONNECTION
};
