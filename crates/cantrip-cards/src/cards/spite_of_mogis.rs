use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Spite of Mogis deals damage to target creature equal to the number of instant and sorcery cards in your graveyard. Scry 1." The cards
/// are counted as the spell resolves, when Spite of Mogis itself is still on the stack (CR 608.2h, 608.2n).
fn damage_by_graveyard_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target_by_instant_and_sorcery_cards_in_your_graveyard(g, item)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], damage_by_graveyard_then_scry), ..oracle::SPITE_OF_MOGIS };
