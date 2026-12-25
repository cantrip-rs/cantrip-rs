use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Exile all white creatures. For each creature exiled this way, its controller draws a card." (CR 701.13a, 608.2h, 121.2c).
fn exile_all_white_creatures_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield_of_color(g, item.object, Color::White);
    let exiled = g.exile_all(&creatures);
    g.end_sentence();
    effects::each_ones_controller_draws(g, &creatures, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_all_white_creatures_creature),
    ..oracle::MARTYRS_CRY
};
