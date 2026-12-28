use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "Add X mana of any one color, where X is 1 plus the exiled creature's mana value. Spend this mana only to cast creature
/// spells." (CR 605.1a, 106.3, 106.6): the creature the cost exiled, as it was on the battlefield (CR 608.2h), where an {X}
/// in its cost is 0 (CR 202.3e) and a token that copies nothing has a mana value of 0.
fn add_one_plus_the_exiled_creatures_mana_value(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let mana_value: u32 = g.mana_ability_cost_objects(CostPart(0)).into_iter().map(|creature| g.mana_value(creature)).sum();
    // The color was named as the ability was activated (CR 106.5).
    let Some(color) = color else { return Ok(()) };
    g.add_restricted_mana(asker.controller, color.mana(), 1 + mana_value, ManaRestriction::CREATURE_SPELLS);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        exile_permanents(1, filters::creature),
        add_by(add_one_plus_the_exiled_creatures_mana_value).choose_color().only_for(ManaRestriction::CREATURE_SPELLS),
        "Exile a creature you control: Add X mana of any one color, where X is 1 plus the exiled creature's mana value. Spend this mana only to cast creature spells.",
    )],
    ..oracle::FOOD_CHAIN
};
