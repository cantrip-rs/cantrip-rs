use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target multicolored card from your graveyard" (CR 105.2b): a card of two or more colors, whatever its mana symbols.
fn multicolored_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[]) && matches!(t, Target::Object(id) if q.chars(id).colors.iter().count() >= 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(multicolored_card_in_your_graveyard)], effects::return_first_target_to_hand),
    ..oracle::REBORN_HOPE
};
