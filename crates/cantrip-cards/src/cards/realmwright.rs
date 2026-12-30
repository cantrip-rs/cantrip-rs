use cantrip_api::*;
use cantrip_mechanics::chosen_type::{add_chosen_type, choose_type_among};
use cantrip_mechanics::lands::BASIC_LAND_TYPES;
use cantrip_mechanics::statics::your_lands;
use cantrip_oracle as oracle;

/// "As this creature enters, choose a basic land type." (CR 614.12a, 205.3i): one of the five basic land types, asked of the
/// entering creature's controller and kept on it as its chosen type.
fn enters_choosing_a_basic_land_type(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose_type_among(g, entering, BASIC_LAND_TYPES.to_vec())?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_basic_land_type),
    statics: &[static_ability(Layer::Type, your_lands, add_chosen_type, "Lands you control are the chosen type in addition to their other types.")],
    ..oracle::REALMWRIGHT
};
