use cantrip_api::*;
use cantrip_mechanics::{effects, station, statics, triggers};
use cantrip_oracle as oracle;

const EIGHT_PLUS: &str = "8+ | Flying, vigilance";

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::destroy_all_tapped_creatures, "When U.S.S. Enterprise-E enters, destroy all tapped creatures."),
        station::ability("Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)"),
    ],
    statics: &[
        static_ability(Layer::Type, station::charged::<8>, station::is_a_creature, EIGHT_PLUS),
        static_ability(Layer::Ability, station::charged::<8>, statics::have_flying_and_vigilance, EIGHT_PLUS).continues(),
        static_ability(Layer::PtSet, station::charged::<8>, statics::base_pt::<7, 7>, EIGHT_PLUS).continues(),
    ],
    ..oracle::U_S_S_ENTERPRISE_E_SOVEREIGN
};
