use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell" (CR 601.2i, 603.2), carrying that spell's mana value (`Fired::data`, `Query::event_data`) for the
/// target of the ability it puts on the stack: "with mana value less than or equal to that spell's mana value" is judged against
/// the spell cast, not the Tyrant (CR 115.1). The subject is none; the data is the only thing the card reads.
fn you_cast_a_spell_carrying_its_mana_value(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => {
            Some(Fired { subject: Target::None, data: [q.mana_value(*spell), 0] })
        }
        _ => None,
    }
}

/// "Target nonland permanent an opponent controls with mana value less than or equal to that spell's mana value" (CR 115.1,
/// 109.4, 202.3): the spell's mana value is `Query::event_data`. Outside a trigger's target filter that is `u32::MAX`, so the
/// "up to one" target allows what some spell could have.
fn nonland_permanent_an_opponent_controls_at_most_the_spells_mana_value(q: &dyn Query, me: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.controller(id) != me.controller
        && !q.chars(id).is(CardType::Land)
        && q.mana_value(id) <= q.event_data()[0])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_spell_carrying_its_mana_value),
            effects::return_first_target_to_hand,
            "Whenever you cast a spell, return up to one target nonland permanent an opponent controls with mana value less than or equal to that spell's mana value to its owner's hand.",
        )
        .targets(&[up_to_one(nonland_permanent_an_opponent_controls_at_most_the_spells_mana_value)]),
    ],
    ..oracle::HAMMERHEAD_TYRANT
};
