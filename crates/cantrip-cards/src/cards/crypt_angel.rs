use cantrip_api::*;
use cantrip_mechanics::{effects, protection, targets, triggers};
use cantrip_oracle as oracle;

/// "Target blue or red creature card from your graveyard" (CR 115.1, 105.2): a creature card in your graveyard that is blue or red,
/// alone or among other colors.
fn blue_or_red_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    // The color words are read through the source's text, so a text-changing effect changes them (CR 612).
    let words = q.words(asker.source);
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(words.color(Color::Blue)) || q.chars(id).colors.has(words.color(Color::Red)))
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::White as u8 }>("Protection from white")],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return target blue or red creature card from your graveyard to your hand.")
            .targets(&[target(blue_or_red_creature_card_in_your_graveyard)]),
    ],
    ..oracle::CRYPT_ANGEL
};
