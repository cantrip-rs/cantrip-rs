use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target spell, nonland permanent, or card in a graveyard" (CR 115.1): a spell on the stack, a nonland permanent, or a card in
/// any graveyard, each as its own filter says.
fn spell_nonland_permanent_or_card_in_a_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL_OR_NONLAND_PERMANENT.filter)(q, asker, t) || (targets::CARD_IN_A_GRAVEYARD.filter)(q, asker, t)
}

/// "The owner of target spell, nonland permanent, or card in a graveyard puts it on their choice of the top or bottom of their
/// library" (CR 401.4, 108.3): the owner chooses (`library::owner_puts_first_target_on_top_or_bottom`); a spell leaves the
/// stack without being countered.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_nonland_permanent_or_card_in_a_graveyard)], library::owner_puts_first_target_on_top_or_bottom),
    ..oracle::ENDLESS_DETOUR
};
