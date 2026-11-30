use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent loses X life, where X is your devotion to black. You gain life equal to
/// the life lost this way." Devotion (CR 700.5) is counted as the ability resolves (CR 608.2h; the Merchant itself
/// counts if it is still on the battlefield), black read through the words of this card's text (CR 612); every
/// opponent loses X together and you gain the total actually lost (CR 119.3).
fn drain_devotion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = g.words(item.object).color(Color::Black);
    let x = devotion(g, item.controller, color) as i32;
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        drain_devotion,
        "When this creature enters, each opponent loses X life, where X is your devotion to black. You gain life equal to the life lost this way.",
    )],
    ..oracle::GRAY_MERCHANT_OF_ASPHODEL
};
