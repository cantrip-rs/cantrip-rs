use cantrip_api::*;
use cantrip_mechanics::chosen_type;
use cantrip_oracle as oracle;

/// "Creatures of the creature type of your choice get +X/+X until end of turn" (CR 107.3a, 608.2d): the X announced for the spell,
/// the chosen type as the spell resolves.
fn creatures_of_chosen_type_get_plus_x_plus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = i32::try_from(item.x).unwrap_or(i32::MAX);
    chosen_type::creatures_of_chosen_type_get(g, item, x, x)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], creatures_of_chosen_type_get_plus_x_plus_x),
    ..oracle::TRIBAL_UNITY
};
