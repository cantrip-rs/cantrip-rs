use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this artifact enters, draw a card." (CR 603.6a, 121.1)
        triggered(triggers::THIS_ENTERS, effects::draw_a_card, "When this artifact enters, draw a card."),
        // "{2}: Add one mana of any color." (CR 605.1a, 106.1)
        mana_ability(cost("{2}"), add_any_color(1), "{2}: Add one mana of any color."),
    ],
    ..oracle::ENERGY_REFRACTOR
};
