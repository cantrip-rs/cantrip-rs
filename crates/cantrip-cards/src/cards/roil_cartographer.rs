use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "{T}, Pay six {E}: Draw three cards." (CR 602.2, 118.3, 107.14): the energy is paid with the tap as a cost; six exactly, and
/// the cost can't be paid with five.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(LANDFALL, effects::you_get_energy::<1>, "Landfall \u{2014} Whenever a land you control enters, you get {E} (an energy counter)."),
        ability(TAP.and(energy(6)), |g, item| effects::draw(g, item, 3), "{T}, Pay six {E}: Draw three cards."),
    ],
    ..oracle::ROIL_CARTOGRAPHER
};
