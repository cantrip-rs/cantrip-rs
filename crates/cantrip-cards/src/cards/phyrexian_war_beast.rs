use cantrip_api::*;
use cantrip_mechanics::effects::source_deals_one_to_controller;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers::THIS_LEAVES;
use cantrip_oracle as oracle;

/// "Sacrifice a land" (CR 701.21a): its controller chooses one land they control, or takes the only one there is. Then, as the
/// same ability resolves, this creature deals 1 damage to its controller (CR 608.2c, 120.3).
fn sacrifice_a_land_and_take_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Land))?;
    source_deals_one_to_controller(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_LEAVES,
        sacrifice_a_land_and_take_one,
        "When this creature leaves the battlefield, sacrifice a land and this creature deals 1 damage to you.",
    )],
    ..oracle::PHYREXIAN_WAR_BEAST
};
