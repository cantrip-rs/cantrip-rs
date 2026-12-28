use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, history, mana};
use cantrip_oracle as oracle;

/// "You may cast this card from your graveyard if you gained life this turn." (CR 601.3, 113.6e-f): by its owner, for its
/// mana cost and at a creature's timing; any life gained this turn counts, gained before it got there or not (the ruling).
fn from_graveyard_if_you_gained_life(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    cast_from_your_graveyard::this_card_by_its_owner(q, asker, card, player) && history::gained_life_this_turn(q, player)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    exile_casts: &[ExileCast { allows: from_graveyard_if_you_gained_life, ..cast_from_your_graveyard::PERMISSION }],
    ..oracle::OATHSWORN_VAMPIRE
};
