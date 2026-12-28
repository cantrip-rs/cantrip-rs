use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Inspired — Whenever this creature becomes untapped, each opponent discards a card, then each opponent mills a card" (CR 207.2c,
/// 701.9, 701.17a, 603.2): every opponent discards, then every opponent mills.
fn each_opponent_discards_then_mills(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_discards_a_card(g, item)?;
    effects::each_opponent_mills::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        each_opponent_discards_then_mills,
        "Inspired \u{2014} Whenever this creature becomes untapped, each opponent discards a card, then each opponent mills a card.",
    )],
    ..oracle::SIREN_OF_THE_SILENT_SONG
};
