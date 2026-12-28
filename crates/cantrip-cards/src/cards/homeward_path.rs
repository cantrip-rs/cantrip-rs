use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Homeward Path is a land with no land type, so its "{T}: Add {C}." is printed on it (CR 605.1a, 205.3i). Its second ability
/// has a {T} cost and adds no mana, so it is an ordinary ability: each player takes back the creatures they own (CR 108.3, 613.1b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(TAP, effects::each_player_gains_control_of_the_creatures_they_own, "{T}: Each player gains control of all creatures they own."),
    ],
    ..oracle::HOMEWARD_PATH
};
