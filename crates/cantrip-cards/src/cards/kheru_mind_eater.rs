use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "That player exiles a card from their hand face down" (CR 406.3): the player it hit chooses the card. It is exiled with this
/// creature (CR 607.2a), whose controller may look at it, and an empty hand exiles nothing.
fn that_player_exiles_a_card_from_hand_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = choose::select(g, player, item.object, Purpose::Exile, hand, select::cards(select::exactly(1)))?;
    let exiled = g.exile_face_down(&chosen, Some(g.linked(item)));
    g.controller_may_look(&exiled);
    Ok(())
}

/// "You may play lands and cast spells from among those cards" (CR 607.2a): whoever controls this creature now, any card exiled
/// with it, while it is on the battlefield. The usual timing holds (CR 305.1, 601.3) and the cards are paid for.
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.exiled_with(q.linked_to(asker)).contains(&card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        that_player_exiles_a_card_from_hand_face_down,
        "Whenever this creature deals combat damage to a player, that player exiles a card from their hand face down.",
    )],
    exile_casts: &[ExileCast {
        text: "You may look at cards exiled with this creature, and you may play lands and cast spells from among those cards.",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::KHERU_MIND_EATER
};
