use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "As this artifact enters, choose a card name." (CR 614.12a.)
    enters: Some(effects::as_this_enters_choose_a_card_name),
    // "Activated abilities of sources with the chosen name can't be activated unless they're mana abilities." (CR 602.5, 605.1a.)
    activation_rules: &[statics::chosen_name_activations_barred],
    ..oracle::PITHING_NEEDLE
};
