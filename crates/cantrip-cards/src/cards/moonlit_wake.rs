use cantrip_api::*;
use cantrip_mechanics::triggers::CREATURE_DIES;
use cantrip_oracle as oracle;

/// "Whenever a creature dies, you gain 1 life." A leaves-the-battlefield ability, looked back on (CR 603.10a): a creature
/// dying as Moonlit Wake leaves with it still triggers it.
fn gain_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(CREATURE_DIES, gain_one, "Whenever a creature dies, you gain 1 life."),
    ],
    ..oracle::MOONLIT_WAKE
};
