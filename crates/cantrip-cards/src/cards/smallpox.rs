use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each player loses 1 life, discards a card, sacrifices a creature of their choice, then sacrifices a land of their choice."
/// (CR 101.4, 119.3, 701.9a, 701.21a): each step is done by every player before the next - the life at once, then the cards chosen
/// in turn order and discarded together, then the creatures, then the lands (the ruling).
fn smallpox(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_loses_life::<1>(g, item)?;
    effects::each_player_discards_a_card(g, item)?;
    effects::each_player_sacrifices_creatures::<1>(g, item)?;
    g.end_sentence();
    effects::each_player_sacrifices_lands::<1>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], smallpox), ..oracle::SMALLPOX };
