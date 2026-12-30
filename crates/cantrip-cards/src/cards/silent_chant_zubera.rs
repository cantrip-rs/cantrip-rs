use cantrip_api::*;
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, you gain 2 life for each Zubera that died this turn." (CR 119.3, 603.10a, 700.4): every Zubera, this one
/// included, whoever controlled it (`history::died_this_turn_with_subtype`), counted as the trigger resolves.
fn gain_two_life_for_each_zubera_that_died_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zubera = g.words(item.object).subtype(Subtype::Zubera);
    let zuberas = history::died_this_turn_with_subtype(g, zubera);
    g.gain_life(item.controller, 2 * zuberas as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        gain_two_life_for_each_zubera_that_died_this_turn,
        "When this creature dies, you gain 2 life for each Zubera that died this turn.",
    )],
    ..oracle::SILENT_CHANT_ZUBERA
};
