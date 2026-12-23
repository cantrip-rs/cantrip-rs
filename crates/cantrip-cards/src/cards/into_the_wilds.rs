use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, look at the top card of your library. If it's a land card, you may put it onto the battlefield."
/// (CR 701.20e, 305.4): a card that is not put onto the battlefield stays on top of the library.
fn look_at_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_may_put_land_onto_battlefield(g, item, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        look_at_the_top_card,
        "At the beginning of your upkeep, look at the top card of your library. If it's a land card, you may put it onto the battlefield.",
    )],
    ..oracle::INTO_THE_WILDS
};
