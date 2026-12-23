use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target red sorcery card from your graveyard" (CR 115.1, 105.2): a sorcery card that is red, alone or among other colors, the
/// color word read through the words of this creature's text (CR 612.2).
fn red_sorcery_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Sorcery])
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(q.words(asker.source).color(Color::Red)))
}

/// "Target blue instant card from your graveyard" (CR 115.1, 105.2): an instant card that is blue, alone or among other colors.
fn blue_instant_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant])
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(q.words(asker.source).color(Color::Blue)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::may_return_first_target_to_hand,
            "When this creature enters, you may return target red sorcery card from your graveyard to your hand.",
        )
        .targets(&[target(red_sorcery_card_in_your_graveyard)]),
        triggered(
            THIS_ENTERS,
            effects::may_return_first_target_to_hand,
            "When this creature enters, you may return target blue instant card from your graveyard to your hand.",
        )
        .targets(&[target(blue_instant_card_in_your_graveyard)]),
    ],
    ..oracle::NUCKLAVEE
};
