use cantrip_api::*;
use cantrip_mechanics::chosen_type;
use cantrip_oracle as oracle;

/// "Creatures of the creature type of your choice get -3/-3 until end of turn" (CR 608.2d): the chosen type, as the spell resolves.
fn creatures_of_chosen_type_get_minus_three_minus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    chosen_type::creatures_of_chosen_type_get(g, item, -3, -3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], creatures_of_chosen_type_get_minus_three_minus_three),
    ..oracle::WITCHS_VENGEANCE
};
