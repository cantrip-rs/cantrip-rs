use cantrip_api::*;
use cantrip_mechanics::sunburst;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Converge \u{2014} When this creature enters, each opponent loses X life and you gain X life, where X is the number of colors
/// of mana spent to cast this spell" (CR 207.2c, 601.2h, 603.2): X is the colors spent on this creature (`sunburst::colors_spent`),
/// read as the trigger resolves; colorless mana is not a color (CR 105.1).
fn drain_by_colors_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = sunburst::colors_spent(g, item.object);
    g.each_opponent_loses_life(item.controller, x);
    g.gain_life(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        drain_by_colors_spent,
        "Converge \u{2014} When this creature enters, each opponent loses X life and you gain X life, where X is the number of colors of mana spent to cast this spell.",
    )],
    ..oracle::RADIANT_EPICURE
};
