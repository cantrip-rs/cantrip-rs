use cantrip_api::*;
use cantrip_mechanics::{choose, cost_reduction, delayed};
use cantrip_oracle as oracle;

/// The card types a spell can have but creature and land (CR 205.2a): the others are never a spell's type.
const TYPES: &[&str] = &["Artifact", "Battle", "Enchantment", "Instant", "Kindred", "Planeswalker", "Sorcery"];

/// "As Stenn enters, choose a card type other than creature or land." (CR 614.12a, 607.2d): asked of its controller however it
/// enters, and kept on the permanent as its chosen option.
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..TYPES.len() as u8)
}

/// "Spells you cast of the chosen type cost {1} less to cast." (CR 601.2f, 118.7a)
fn chosen_type_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::spells_you_cast_of_chosen_card_type(q, &CARD, source, player, costed, 1)
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: TYPES,
    cost_changes: &[chosen_type_spells_cost_less],
    abilities: &[ability(
        cost("{1}{W}{U}"),
        delayed::exile_this_then_return_at_next_end_step_0,
        "{1}{W}{U}: Exile Stenn. Return it to the battlefield under its owner's control at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return it to the battlefield under its owner's control.")],
    ..oracle::STENN_PARANOID_PARTISAN
};
