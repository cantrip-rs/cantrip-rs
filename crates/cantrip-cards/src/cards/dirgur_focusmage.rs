use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, prepare, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell with mana value 5 or greater from your hand" (CR 601.2a, 202.3): its mana value on
/// the stack, so X is the number chosen for it (CR 202.3e) and what was paid does not matter.
fn you_cast_a_big_instant_or_sorcery_from_your_hand(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = event else { return None };
    triggers::you_cast_an_instant_or_sorcery_from_your_hand(q, me, event).filter(|_| q.mana_value(*spell) >= 5)
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_big_instant_or_sorcery_from_your_hand),
        prepare::become_prepared,
        "Whenever you cast an instant or sorcery spell with mana value 5 or greater from your hand, this creature becomes prepared.",
    )],
    prepare: Some(&crate::braingeyser::CARD),
    ..oracle::DIRGUR_FOCUSMAGE
};
