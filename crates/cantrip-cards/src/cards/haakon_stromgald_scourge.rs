use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards};
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "You may cast Knight spells from your graveyard" (CR 601.3, 601.3e, 604.1): a permission for the card's own costs, of a card in its
/// controller's graveyard that is a Knight as it would be cast. The subtype is read through the words of this text (CR 612.2).
fn cast_a_knight(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let chars = q.chars(card);
    if player != asker.controller || !chars.has_subtype(q.words(asker.source).subtype(Subtype::Knight)) {
        return None;
    }
    let def = q.card(chars.card);
    def.has_cost.then(|| Cost::mana(def.cost))
}

/// "You may cast this card from your graveyard" is the core's (`Keyword::CastFromYourGraveyard`).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CastFromYourGraveyard]),
    // "... but not from anywhere else" (CR 601.3), whatever else would let it be cast.
    cast_only_if: Some(graveyards::this_card_is_in_your_graveyard),
    granted_ways: &[GrantedWay {
        text: "As long as Haakon is on the battlefield, you may cast Knight spells from your graveyard.",
        cost: cast_a_knight,
        permission: true,
        ..GrantedWay::CAST
    }],
    abilities: &[triggered(THIS_DIES, effects::you_lose_life::<2>, "When Haakon dies, you lose 2 life.")],
    ..oracle::HAAKON_STROMGALD_SCOURGE
};
