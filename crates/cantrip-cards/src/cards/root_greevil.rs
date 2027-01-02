use cantrip_api::*;
use cantrip_mechanics::choose_color;
use cantrip_oracle as oracle;

/// "{2}{G}, {T}, Sacrifice this creature: Destroy all enchantments of the color of your choice." (CR 701.8a, 701.21a, 608.2d). The
/// colour is chosen as the ability resolves; the enchantments of that colour are then read and destroyed together.
fn destroy_enchantments_of_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    let battlefield: Vec<ObjectId> = g.state().battlefield().to_vec();
    let mut doomed = Vec::new();
    for id in battlefield {
        let chars = g.chars(id);
        if chars.is(CardType::Enchantment) && chars.colors.has(color) {
            doomed.push(id);
        }
    }
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}").and(TAP).and(SACRIFICE_THIS),
        destroy_enchantments_of_chosen_color,
        "{2}{G}, {T}, Sacrifice this creature: Destroy all enchantments of the color of your choice.",
    )],
    ..oracle::ROOT_GREEVIL
};
