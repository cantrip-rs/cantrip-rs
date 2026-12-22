use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target black creature card in your graveyard" (CR 115.1, 105.2): one that is black, whatever other colors it has, the color
/// word read through the words of this spell's text (CR 612.2).
fn black_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(q.words(asker.source).color(Color::Black)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(black_creature_card_in_your_graveyard)], effects::return_first_target_to_hand),
    madness: Some(mana("{0}")),
    ..oracle::CALL_TO_THE_NETHERWORLD
};
