use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Add {R}{R}{R}." (CR 106.4), as the spell resolves.
fn add_three_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], add_three_red),
    // As an additional cost to cast this spell, sacrifice a creature (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::INFERNAL_PLUNGE
};
