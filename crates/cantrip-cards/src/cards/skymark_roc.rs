use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ATTACKS_SUBJECT};
use cantrip_oracle as oracle;

/// "Target creature defending player controls with toughness 2 or less" (CR 115.1, 508.5): the player this creature attacks, or the
/// controller of the planeswalker it attacks.
fn creature_with_toughness_2_or_less_defending_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_defending_player_controls(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).toughness.is_some_and(|toughness| toughness <= 2))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_SUBJECT,
        effects::may_return_first_target_to_hand,
        "Whenever this creature attacks, you may return target creature defending player controls with toughness 2 or less to its owner's hand.",
    )
    .targets(&[target(creature_with_toughness_2_or_less_defending_player_controls)])],
    ..oracle::SKYMARK_ROC
};
