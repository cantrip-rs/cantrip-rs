use cantrip_api::*;
use cantrip_mechanics::effects::creatures_on_the_battlefield;
use cantrip_oracle as oracle;

/// "Destroy all green creatures. They can't be regenerated" (CR 701.19c, 105.2): every green creature on the battlefield, whoever
/// controls it, destroyed at once; the colour read through the words of the spell (CR 612.2).
fn destroy_green_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    let doomed: Vec<ObjectId> = creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).colors.has(green)).collect();
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_green_creatures),
    ..oracle::PERISH
};
