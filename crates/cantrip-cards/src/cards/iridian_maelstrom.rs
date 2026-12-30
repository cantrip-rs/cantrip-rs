use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy each creature that isn't all colors." (CR 701.8a, 105.2): only a creature that is white, blue, black, red and green at once
/// is spared, whoever controls it. A colorless creature is destroyed.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let all_colors = |id: ObjectId| Color::ALL.iter().all(|&color| g.chars(id).colors.has(color));
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !all_colors(id)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::IRIDIAN_MAELSTROM
};
