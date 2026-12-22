use cantrip_api::*;
use cantrip_mechanics::{effects, foretell};
use cantrip_oracle as oracle;

/// "Each player sacrifices two creatures." (CR 701.21a). Foretell {2}{B}{B} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_player_sacrifices_creatures::<2>),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{2}{B}{B}")),
    ..oracle::TERGRIDS_SHADOW
};
