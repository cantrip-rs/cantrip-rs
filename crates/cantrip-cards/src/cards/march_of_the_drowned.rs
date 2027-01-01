use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Pirate cards from your graveyard": any card with the type, read through the words of this card's text (CR 612.2).
fn pirate_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Pirate])
}

/// "Choose one" (CR 700.2). The two Pirate cards are two different targets (CR 601.2c); one that has left is skipped (CR 608.2b).
static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target creature card from your graveyard to your hand.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    mode(effects::return_each_target_to_hand, "Return two target Pirate cards from your graveyard to your hand.")
        .targets(&[target(pirate_card_in_your_graveyard).between(2, 2)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MARCH_OF_THE_DROWNED };
