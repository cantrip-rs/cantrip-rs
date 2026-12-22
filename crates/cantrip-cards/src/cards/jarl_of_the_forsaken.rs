use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, history, triggers};
use cantrip_oracle as oracle;

/// "Target creature or planeswalker an opponent controls that was dealt damage this turn" (CR 115.1, 120.3): a creature or planeswalker
/// on the battlefield under an opponent's control that has been dealt damage this turn, as it is chosen and again as the ability
/// resolves (CR 608.2b). Damage from an earlier turn does not count (`was_dealt_damage_this_turn` is this turn's history only).
fn creature_or_planeswalker_an_opponent_controls_that_was_dealt_damage_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id)
        && (q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Planeswalker))
        && q.controller(id) != asker.controller
        && history::was_dealt_damage_this_turn(q.history(), id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        foretell::ABILITY,
        triggered(
            triggers::THIS_ENTERS,
            effects::destroy_first_target,
            "When this creature enters, destroy target creature or planeswalker an opponent controls that was dealt damage this turn.",
        )
        .targets(&[target(creature_or_planeswalker_an_opponent_controls_that_was_dealt_damage_this_turn)]),
    ],
    foretell: Some(mana("{1}{B}")),
    ..oracle::JARL_OF_THE_FORSAKEN
};
