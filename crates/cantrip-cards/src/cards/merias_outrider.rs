use cantrip_api::*;
use cantrip_mechanics::{domain, effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Domain \u{2014} When this creature enters, it deals damage to each opponent equal to the number of basic land types among lands you control"
/// (CR 608.2h, 305.6): the count is made as the trigger resolves, for its controller.
fn damage_each_opponent_per_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as u32;
    effects::damage_each_opponent(g, item, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        damage_each_opponent_per_type,
        "Domain \u{2014} When this creature enters, it deals damage to each opponent equal to the number of basic land types among lands you control.",
    )],
    ..oracle::MERIAS_OUTRIDER
};
