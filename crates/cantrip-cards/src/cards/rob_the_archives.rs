use cantrip_api::*;
use cantrip_mechanics::{casualty, library};
use cantrip_oracle as oracle;

/// "Exile the top two cards of your library. You may play those cards this turn." Casualty 1 copies the spell (CR 702.153a, 707.10),
/// and each of the two exiles its own two cards.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::exile_top_two_play_this_turn),
    optional_cost: Some(casualty::optional::<1>()),
    labels: &["Cast without casualty", "Casualty 1: sacrifice a creature with power 1 or greater"],
    abilities: &[casualty::trigger("Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When you do, copy this spell.)")],
    ..oracle::ROB_THE_ARCHIVES
};
