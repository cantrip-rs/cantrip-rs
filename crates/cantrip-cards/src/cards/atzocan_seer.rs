use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Dinosaur card from your graveyard" (CR 115.1, 109.5, 205.3): a card of any card type in the graveyard of the
/// ability's controller with the creature type Dinosaur, read through the words of this ability's text (CR 612.2).
fn dinosaur_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Dinosaur])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        // No {T} in the cost (CR 602.1a): it may be activated while tapped or the turn the creature came.
        ability(SACRIFICE_THIS, effects::return_first_target_to_hand, "Sacrifice this creature: Return target Dinosaur card from your graveyard to your hand.")
            .targets(&[target(dinosaur_card_in_your_graveyard)]),
    ],
    ..oracle::ATZOCAN_SEER
};
