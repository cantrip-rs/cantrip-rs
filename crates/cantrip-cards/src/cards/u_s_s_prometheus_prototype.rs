use cantrip_api::*;
use cantrip_mechanics::{effects, station, statics, triggers};
use cantrip_oracle as oracle;

/// The 4+ striation, "Flying" with the 6/6 station box (CR 722.2b).
const FOUR_PLUS: &str = "4+ | Flying";

/// The 8+ striation's ability, Multivector Assault Mode (CR 722.2a).
const MULTIVECTOR: &str =
    "Whenever U.S.S. Prometheus deals combat damage to an opponent, it deals that much damage to each other opponent.";

const EIGHT_PLUS: &str = "8+ | Multivector Assault Mode";

pub static CARD: CardDef = CardDef {
    abilities: &[station::ability(
        "Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 4+.)",
    )],
    statics: &[
        static_ability(Layer::Type, station::charged::<4>, station::is_a_creature, FOUR_PLUS),
        static_ability(Layer::Ability, station::charged::<4>, statics::have_flying, FOUR_PLUS).continues(),
        static_ability(Layer::PtSet, station::charged::<4>, statics::base_pt::<6, 6>, FOUR_PLUS).continues(),
        static_ability(Layer::Ability, station::charged::<8>, station::has::<0>, EIGHT_PLUS),
    ],
    delayed: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
        effects::this_deals_that_much_damage_to_each_other_opponent,
        MULTIVECTOR,
    )
    .damage_amount()],
    ..oracle::U_S_S_PROMETHEUS_PROTOTYPE
};
