use cantrip_api::*;
use cantrip_mechanics::{effects, spectacle, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, discard a card, then draw a card. If this creature's spectacle cost was paid, instead discard
/// your hand, then draw three cards." (CR 603.6a, 702.137a, 701.9, 121.1). The permanent the spell became is asked (CR 400.7d), and one
/// that a copy of the spell became paid as the spell did (CR 707.10).
fn discard_then_draw_or_spectacle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if spectacle::paid(g, item.object) {
        effects::discard_hand_then_draw(g, item, 3)
    } else {
        effects::discard_then_draw(g, item, 1)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        discard_then_draw_or_spectacle,
        "When this creature enters, discard a card, then draw a card. If this creature's spectacle cost was paid, instead discard your hand, then draw three cards.",
    )],
    ways: &[spectacle::way(mana("{2}{B}{R}"), "Spectacle {2}{B}{R}")],
    ..oracle::RIX_MAADI_REVELER
};
