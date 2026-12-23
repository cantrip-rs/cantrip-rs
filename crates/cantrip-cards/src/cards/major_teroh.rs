use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Exile all black creatures." (CR 701.13a): every black creature on the battlefield at once, whoever controls it.
fn exile_all_black_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield_of_color(g, item.object, Color::Black);
    g.exile_all(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{W}{W}").and(SACRIFICE_THIS),
        exile_all_black_creatures,
        "{3}{W}{W}, Sacrifice Major Teroh: Exile all black creatures.",
    )],
    ..oracle::MAJOR_TEROH
};
