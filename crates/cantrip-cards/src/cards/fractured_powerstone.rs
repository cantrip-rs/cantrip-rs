use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." (CR 605.1a) and "{T}: Roll the planar die. Activate only as a sorcery." (CR 602.5d). A game here has no
/// planes, so rolling the planar die does nothing: the cost is paid and the ability resolves with no effect (the ruling of
/// 2012-06-01: "In non-Planechase games, Fractured Powerstone's second ability will have no effect").
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(TAP, no_effect, "{T}: Roll the planar die. Activate only as a sorcery.").sorcery_speed(),
    ],
    ..oracle::FRACTURED_POWERSTONE
};
