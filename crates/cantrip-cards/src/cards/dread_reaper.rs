use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, you lose 5 life." (CR 119.3.)
fn you_lose_five_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 5);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, you_lose_five_life, "When this creature enters, you lose 5 life."),
    ],
    ..oracle::DREAD_REAPER
};
