use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, you lose 4 life." (CR 119.3.)
fn you_lose_four_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, you_lose_four_life, "When this creature enters, you lose 4 life."),
    ],
    ..oracle::VAMPIRIC_SPIRIT
};
