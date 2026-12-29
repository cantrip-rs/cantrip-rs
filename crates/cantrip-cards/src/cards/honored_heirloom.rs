use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any color." "{2}, {T}: Exile target card from a graveyard."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{2}").and(TAP), effects::exile_first_target, "{2}, {T}: Exile target card from a graveyard.").targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::HONORED_HEIRLOOM
};
