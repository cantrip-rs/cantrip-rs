use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, history, mana};
use cantrip_oracle as oracle;

/// "You may cast this card from your graveyard if a creature not named Ebondeath, Dracolich died this turn." (CR 601.3, 700.4):
/// asked of the history as the cast is proposed; a creature is judged by the name it last had on the battlefield, and it doesn't
/// matter whether this card was in the graveyard then (the card's rulings).
fn while_another_creature_died_this_turn(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    cast_from_your_graveyard::this_card_by_its_owner(q, asker, card, player)
        && history::creatures_died_this_turn_that(q, None, |died| died.name != oracle::EBONDEATH_DRACOLICH.name) > 0
}

pub static CARD: CardDef = CardDef {
    // "Ebondeath enters tapped." (CR 614.1c)
    enters: Some(mana::enters_tapped),
    exile_casts: &[ExileCast { allows: while_another_creature_died_this_turn, ..cast_from_your_graveyard::PERMISSION }],
    ..oracle::EBONDEATH_DRACOLICH
};
