use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_END_STEP, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{B}: Mill a card." (CR 701.17): mandatory, one card, from the controller's library.
        ability(cost("{B}"), effects::you_mill::<1>, "{B}: Mill a card."),
        // "Delirium — At the beginning of your end step, if there are four or more card types among cards in your graveyard,
        // transform this enchantment." (CR 603.4: the condition is checked as the trigger happens and as it resolves).
        triggered(
            YOUR_END_STEP,
            effects::transform_self,
            "Delirium \u{2014} At the beginning of your end step, if there are four or more card types among cards in your graveyard, transform this enchantment.",
        )
        .condition(you_have_delirium),
    ],
    // The back face, Ancient of the Equinox (CR 701.27a), comes from the oracle data (`back` of AUTUMNAL_GLOOM).
    ..oracle::AUTUMNAL_GLOOM
};
