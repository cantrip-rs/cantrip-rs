use cantrip_api::*;
use cantrip_mechanics::{effects, library, statics};
use cantrip_oracle as oracle;

/// "Spells with the chosen name cost {3} more to cast" (CR 601.2f, 118.7): any player's, the controller's too, judged by the
/// name the spell is cast with; its mana value is unchanged.
fn chosen_name_spells_cost_three_more(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    match q.state().chosen_card(q.text_linked(source)) {
        Some(name) if library::object_has_name(q, spell, name) => CostDelta::more(3),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::as_this_enters_choose_a_card_name),
    cost_changes: &[chosen_name_spells_cost_three_more],
    // "Activated abilities of sources with the chosen name can't be activated unless they're mana abilities." (CR 602.5, 605.1a.)
    activation_rules: &[statics::chosen_name_activations_barred],
    ..oracle::DISRUPTOR_FLUTE
};
