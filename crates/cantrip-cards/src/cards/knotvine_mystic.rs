use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{1}, {T}: Add {R}{G}{W}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(cost("{1}").and(TAP), add_each(&[Mana::R, Mana::G, Mana::W]), "{1}, {T}: Add {R}{G}{W}.")],
    ..oracle::KNOTVINE_MYSTIC
};
