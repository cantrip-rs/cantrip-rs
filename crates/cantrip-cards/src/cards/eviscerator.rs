use cantrip_api::*;
use cantrip_mechanics::protection;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, you lose 5 life." (CR 119.3.)
fn you_lose_five_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 5);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::White as u8 }>("Protection from white"),
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, you_lose_five_life, "When this creature enters, you lose 5 life."),
    ],
    ..oracle::EVISCERATOR
};
