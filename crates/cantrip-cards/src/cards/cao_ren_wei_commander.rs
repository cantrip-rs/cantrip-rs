use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, you lose 3 life." (CR 119.3.)
fn you_lose_three_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, you_lose_three_life, "When Cao Ren enters, you lose 3 life."),
    ],
    ..oracle::CAO_REN_WEI_COMMANDER
};
