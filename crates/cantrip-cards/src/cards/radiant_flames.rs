use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst};
use cantrip_oracle as oracle;

/// Converge: "Radiant Flames deals X damage to each creature, where X is the number of colors of mana spent to cast this spell"
/// (CR 207.2c, 120.3, 608.2c): X is the colors spent (`sunburst::colors_spent`), read as it resolves, so a copy, which was not
/// cast, deals none. Every creature takes the damage together, its controller's included.
fn damage_each_creature_by_colors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = sunburst::colors_spent(g, item.object) as u32;
    effects::damage_each_creature(g, item, x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], damage_each_creature_by_colors), ..oracle::RADIANT_FLAMES };
