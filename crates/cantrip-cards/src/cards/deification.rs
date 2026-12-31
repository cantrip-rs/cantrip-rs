use cantrip_api::*;
use cantrip_mechanics::{chosen_type, statics};
use cantrip_oracle as oracle;

/// "Planeswalkers you control of the chosen type" (CR 205.3j).
fn planeswalkers_you_control_of_the_chosen_type(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let s = q.state();
    so_far.is(CardType::Planeswalker)
        && s.obj(affected).controller == s.obj(source).controller
        && s.chosen_subtype(q.linked_to(source)).is_some_and(|t| so_far.has_subtype(t))
}

/// "As long as you control a creature, if damage dealt to a planeswalker you control of the chosen type would result in all loyalty
/// counters on it being removed": asked of all the damage of one event together, so a creature destroyed by the same combat damage is
/// still there (the 2023-05-12 ruling, CR 704.3).
fn damage_would_remove_the_last_loyalty_counter(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::LoyaltyLoss(l) = proposal else { return false };
    let it = q.chars(l.permanent);
    l.controller == asker.controller
        && it.is(CardType::Planeswalker)
        && q.state().chosen_subtype(q.text_linked(asker.source)).is_some_and(|t| it.has_subtype(t))
        && i64::from(l.amount) >= i64::from(q.obj(l.permanent).counters(CounterKind::Loyalty))
        && q.state().battlefield().iter().any(|&id| q.controller(id) == asker.controller && q.chars(id).is(CardType::Creature))
}

/// "... instead all but one of those counters are removed." The damage is dealt as it was (CR 120.3c, 120.4c).
fn all_but_one(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LoyaltyLoss(l) = proposal {
        l.amount = l.amount.saturating_sub(1);
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(chosen_type::enters_choosing_a_planeswalker_type),
    statics: &[static_ability(
        Layer::Ability,
        planeswalkers_you_control_of_the_chosen_type,
        statics::have_hexproof,
        "Planeswalkers you control of the chosen type have hexproof.",
    )],
    replacements: &[replacement(
        ReplacementKind::LoyaltyLoss,
        damage_would_remove_the_last_loyalty_counter,
        all_but_one,
        "leaves one loyalty counter on the planeswalker",
    )],
    ..oracle::DEIFICATION
};
