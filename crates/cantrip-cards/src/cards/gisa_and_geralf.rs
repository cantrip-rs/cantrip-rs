use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, effects, history, triggers};
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may cast a Zombie creature spell from your graveyard." (CR 601.3): a permission for the
/// card's own costs (`GrantedWay::permission`), only on their controller's own turn, once for each object of theirs. "Zombie" is
/// read through the words of this card's text (CR 612.2).
fn cast_a_zombie_creature(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let zombie = q.words(asker.source).subtype(Subtype::Zombie);
    if q.state().turn.active != player || !q.chars(card).has_subtype(zombie) || history::permission_used_this_turn(q, asker) {
        return None;
    }
    cast_from_your_graveyard::card_of_type::<{ CardType::Creature as u8 }>(q, asker, card, player)
}

pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: "Once during each of your turns, you may cast a Zombie creature spell from your graveyard.",
        cost: cast_a_zombie_creature,
        permission: true,
        ..GrantedWay::CAST
    }],
    abilities: &[triggered(triggers::THIS_ENTERS, effects::you_mill::<4>, "When Gisa and Geralf enters, mill four cards.")],
    ..oracle::GISA_AND_GERALF
};
