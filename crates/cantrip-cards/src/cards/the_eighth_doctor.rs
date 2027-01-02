use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may play a historic land or cast a historic permanent spell from your graveyard" (CR 700.6,
/// 110.4b): a permission (`GrantedWay::permission`) for the spell's own mana cost, or an alternative one; a land takes your land play.
/// One use of either, by this permanent, spends it for the turn. A legendary instant or sorcery is historic, but no permanent spell.
fn historic_from_graveyard(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller || q.state().turn.active != player || history::permission_used_this_turn(q, asker) {
        return None;
    }
    let c = q.chars(card);
    if !triggers::is_historic_chars(&c) || c.is(CardType::Instant) || c.is(CardType::Sorcery) {
        return None;
    }
    Some(Cost::mana(q.card(c.card).cost))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::you_mill::<3>, "When The Eighth Doctor enters, mill three cards.")],
    granted_ways: &[GrantedWay {
        text: "Once during each of your turns, you may play a historic land or cast a historic permanent spell from your graveyard. If you do, it gains \"If this permanent would leave the battlefield, exile it instead of putting it anywhere else.\"",
        cost: historic_from_graveyard,
        lands: true,
        gains: Some(0),
        permission: true,
        ..GrantedWay::CAST
    }],
    delayed: &[AbilityDef::ExileOnLeave(ExileOnLeaveDef { text: "If this permanent would leave the battlefield, exile it instead of putting it anywhere else." })],
    ..oracle::THE_EIGHTH_DOCTOR
};
