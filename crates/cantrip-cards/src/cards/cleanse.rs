use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all black creatures." (CR 608.2, 701.8a).
fn destroy_all_black_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield_of_color(g, item.object, Color::Black);
    g.destroy_all(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_black_creatures),
    ..oracle::CLEANSE
};
