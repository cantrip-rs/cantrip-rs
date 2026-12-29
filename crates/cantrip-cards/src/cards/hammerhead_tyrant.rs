use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target nonland permanent an opponent controls with mana value less than or equal to that spell's mana value" (CR 115.1,
/// 109.4, 202.3): that of the spell cast (`Query::event_subject`) as it is when the target is chosen and again as the ability
/// resolves (CR 608.2b), with the value its X has then (CR 202.3e), or as it last was on the stack (CR 608.2h). Outside a trigger's
/// target filter there is no spell, and any mana value could be one's.
fn nonland_permanent_an_opponent_controls_at_most_the_spells_mana_value(q: &dyn Query, me: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.controller(id) != me.controller
        && !q.chars(id).is(CardType::Land)
        && q.event_subject().object().is_none_or(|spell| q.mana_value(id) <= q.mana_value(spell)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_about_it),
            effects::return_first_target_to_hand,
            "Whenever you cast a spell, return up to one target nonland permanent an opponent controls with mana value less than or equal to that spell's mana value to its owner's hand.",
        )
        .targets(&[up_to_one(nonland_permanent_an_opponent_controls_at_most_the_spells_mana_value)]),
    ],
    ..oracle::HAMMERHEAD_TYRANT
};
