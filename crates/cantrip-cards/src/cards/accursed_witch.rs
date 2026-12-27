use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Spells your opponents cast that target this creature cost {1} less to cast" (CR 601.2f): the caster is an opponent of the Witch's
/// controller and the spell's chosen targets include it, whatever else it targets. An ability is no spell.
fn opponents_spells_that_target_this_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Spell(_) = costed else { return CostDelta::NONE };
    if !q.state().opponents(q.controller(source)).any(|p| p == player) || !targets.contains(&Target::Object(source)) {
        return CostDelta::NONE;
    }
    CostDelta::less(1)
}

/// "Spells you cast that target enchanted player cost {1} less to cast" (CR 601.2f, 303.4b): the Curse's controller casts them, and
/// the player it is attached to is among their targets.
fn your_spells_that_target_enchanted_player_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Spell(_) = costed else { return CostDelta::NONE };
    match q.obj(source).attached_player {
        Some(enchanted) if player == q.controller(source) && targets.contains(&Target::Player(enchanted)) => CostDelta::less(1),
        _ => CostDelta::NONE,
    }
}

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    cost_changes: &[your_spells_that_target_enchanted_player_cost_less],
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        effects::that_player_loses_life_you_gain_life::<1>,
        "At the beginning of enchanted player's upkeep, that player loses 1 life and you gain 1 life.",
    )],
    ..oracle::INFECTIOUS_CURSE
};

pub static CARD: CardDef = CardDef {
    cost_changes: &[opponents_spells_that_target_this_cost_less],
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::return_it_transformed_attached_to_first_target,
        "When this creature dies, return it to the battlefield transformed under your control attached to target opponent.",
    )
    .targets(&[targets::OPPONENT])],
    back: Some(&BACK),
    ..oracle::ACCURSED_WITCH
};
