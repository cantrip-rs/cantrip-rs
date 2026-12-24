use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If you would planeswalk" is no replacement here: a player may planeswalk only during a Planechase game (CR 701.31a), which
/// Cantrip doesn't play, so there is never a planeswalk to replace.
pub static CARD: CardDef = CardDef { abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")], ..oracle::SUSAN_FOREMAN };
