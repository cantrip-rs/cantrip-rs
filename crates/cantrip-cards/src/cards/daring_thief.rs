use cantrip_api::*;
use cantrip_mechanics::{exchange, targets, triggers};
use cantrip_oracle as oracle;

/// "Target permanent an opponent controls that shares a card type with it", "it" being the first target.
fn opponents_permanent_sharing_a_card_type(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PERMANENT_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if targets::shares_a_type_with_the_first_target(q, id, &CardType::ALL))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        exchange::may_exchange_control_of_two_targets,
        "Whenever this creature becomes untapped, you may exchange control of target nonland permanent you control and target permanent an opponent controls that shares a card type with it.",
    )
    .targets(&[targets::NONLAND_PERMANENT_YOU_CONTROL, target(opponents_permanent_sharing_a_card_type)])],
    ..oracle::DARING_THIEF
};
