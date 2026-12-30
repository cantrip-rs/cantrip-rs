use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target green card from your graveyard" (CR 115.1, 105.2): a card in the asker's own graveyard that is green, alone or among
/// other colors, the color word read through the source's text (CR 612.2).
fn green_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[])
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(q.words(asker.source).color(Color::Green)))
}

/// "Return target green card from your graveyard to your hand" (CR 400.3): a sorcery; the target is gone and it does nothing if
/// the card has left the graveyard by then (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(green_card_in_your_graveyard)], effects::return_first_target_to_hand),
    ..oracle::REVIVE
};
