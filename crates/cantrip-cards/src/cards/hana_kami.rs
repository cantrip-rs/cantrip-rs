use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Arcane card from your graveyard" (CR 115.1): a card in your graveyard with the Arcane subtype.
fn arcane_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Arcane])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(SACRIFICE_THIS),
        effects::return_first_target_to_hand,
        "{1}{G}, Sacrifice this creature: Return target Arcane card from your graveyard to your hand.",
    )
    .targets(&[target(arcane_card_in_your_graveyard)])],
    ..oracle::HANA_KAMI
};
