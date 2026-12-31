use cantrip_api::*;
use cantrip_mechanics::{choose, lands, offering, regenerate, select, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "That player exiles a card from their hand" (CR 406.3): the player it hit chooses a card from its hand, and it is exiled face up.
/// Its controller may play that card for as long as it remains exiled (CR 400.7), lands and spells alike, paying its costs as usual
/// (CR 305.1, 601.2). An empty hand exiles nothing.
fn that_player_exiles_a_card_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = choose::select(g, player, item.object, Purpose::Exile, hand, select::cards(select::exactly(1)))?;
    for card in g.exile_all(&chosen) {
        g.allow_play(card, item.controller, PlayGrant { lands: true, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            that_player_exiles_a_card_from_hand,
            "Whenever this creature deals combat damage to a player, that player exiles a card from their hand. You may play that card for as long as it remains exiled.",
        ),
        ability(sacrifice(1, offering::of_subtype::<{ lands::sub(Subtype::Human) }>), regenerate::this_effect, "Sacrifice a Human: Regenerate this creature."),
    ],
    ..oracle::FIEND_OF_THE_SHADOWS
};
