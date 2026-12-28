use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all nonwhite creatures." (CR 701.8a): every creature on the battlefield that is not white, whoever controls it,
/// destroyed at once. A colourless creature is nonwhite (CR 105.2c). The colour is read through the spell's own words (CR 612.2).
fn destroy_all_nonwhite_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let white = g.words(item.object).color(Color::White);
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.chars(id).colors.has(white)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_nonwhite_creatures), ..oracle::MASS_CALCIFY };
