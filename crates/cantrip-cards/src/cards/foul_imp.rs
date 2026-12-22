use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, you lose 2 life." (CR 119.3.)
fn you_lose_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, you_lose_two_life, "When this creature enters, you lose 2 life."),
    ],
    ..oracle::FOUL_IMP
};
