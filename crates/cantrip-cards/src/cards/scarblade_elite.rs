use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile an Assassin card from your graveyard" (CR 118.3, 701.13): the cost offers the payer the cards of their own graveyard
/// (`exile_from_graveyard_of`), and this keeps the Assassins, the word read through this card's own text (CR 612.2).
fn is_your_assassin_card(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    q.chars(card).has_subtype(q.words(asker.source).subtype(Subtype::Assassin))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(exile_from_graveyard_of(1, is_your_assassin_card)),
        effects::destroy_first_target,
        "{T}, Exile an Assassin card from your graveyard: Destroy target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SCARBLADE_ELITE
};
