use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may cast an Aura or Equipment spell from your graveyard." (CR 601.3, 601.3e, 604.1):
/// a permission for the card's own costs, on its controller's turn only, once a turn for each object, of a card in their own
/// graveyard that is an Aura or Equipment as it would be cast. The subtypes are read through the words of this text (CR 612.2).
fn cast_an_aura_or_equipment(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller || q.state().turn.active != player || history::permission_used_this_turn(q, asker) {
        return None;
    }
    let words = q.words(asker.source);
    let chars = q.chars(card);
    if !chars.has_subtype(words.subtype(Subtype::Aura)) && !chars.has_subtype(words.subtype(Subtype::Equipment)) {
        return None;
    }
    let def = q.card(chars.card);
    def.has_cost.then(|| Cost::mana(def.cost))
}

/// Vigilance, trample and lifelink are the core's.
pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: "Once during each of your turns, you may cast an Aura or Equipment spell from your graveyard.",
        cost: cast_an_aura_or_equipment,
        permission: true,
        ..GrantedWay::CAST
    }],
    ..oracle::DANITHA_NEW_BENALIAS_LIGHT
};
