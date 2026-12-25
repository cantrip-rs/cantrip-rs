use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return them to the battlefield tapped": the cards are in your graveyard, so they are yours (CR 400.3, 110.2a).
fn return_them_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_targets_to_battlefield_tapped_under_their_owners(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::permanent_card_in_your_graveyard_from_battlefield_this_turn).between(0, 2)], return_them_tapped),
    ..oracle::BROUGHT_BACK
};
