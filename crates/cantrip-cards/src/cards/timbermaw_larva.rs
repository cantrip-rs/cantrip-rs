use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, pump, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it gets +1/+1 until end of turn for each Forest you control" (CR 611.2a): the Forests counted as
/// this resolves; the word is read through this creature's own text (CR 612), as spider_mobile.rs reads Spider.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let forest = g.words(item.object).subtype(Subtype::Forest);
    let forests = permanents_with_subtype_you_control(g, item.controller, forest) as i32;
    pump(g, item.object, item.object, forests, forests);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, it gets +1/+1 until end of turn for each Forest you control.",
    )],
    ..oracle::TIMBERMAW_LARVA
};
