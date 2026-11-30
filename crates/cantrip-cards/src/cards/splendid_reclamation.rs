use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Return all land cards from your graveyard to the battlefield tapped." Every land card in its controller's graveyard,
/// put onto the battlefield together (CR 603.6a: each sees the others enter) and tapped (CR 110.5b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::return_all_land_cards_from_graveyard_tapped(g, item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SPLENDID_RECLAMATION };
