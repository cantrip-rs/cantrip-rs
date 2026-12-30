use cantrip_api::*;
use cantrip_mechanics::{domain, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 blue Bird creature token with flying for each basic land type among lands you control" (CR 111.1, 305.6): the count
/// is made as the spell resolves, for its controller.
fn create_a_blue_bird_per_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::BLUE_BIRD_1_1, n)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_a_blue_bird_per_type), ..oracle::ORDERED_MIGRATION };
