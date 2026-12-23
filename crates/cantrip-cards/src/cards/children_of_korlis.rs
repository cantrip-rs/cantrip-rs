use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain life equal to the life you've lost this turn" (CR 119.3, 608.2h): the whole turn's losses, read as the ability
/// resolves. Life gained in between takes nothing off them.
fn gain_life_lost_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lost = g.history().life_lost(item.controller) as i32;
    effects::gain_life(g, item, lost)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        gain_life_lost_this_turn,
        "Sacrifice this creature: You gain life equal to the life you've lost this turn. (Damage causes loss of life.)",
    )],
    ..oracle::CHILDREN_OF_KORLIS
};
