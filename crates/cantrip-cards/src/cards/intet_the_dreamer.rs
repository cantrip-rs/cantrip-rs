use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("ExileTopFaceDown", "pay {cost}?", "Exile the top card of your library face down and play it free while Intet remains", "Pay {cost}", "Don't pay");

/// "You may pay {2}{U}. If you do, exile the top card of your library face down. You may look at that card for as long as it remains
/// exiled. You may play that card without paying its mana cost for as long as Intet remains on the battlefield." (CR 118.12, 406.3, 601.3,
/// 305.1): whoever controls Intet (the ruling), and nothing if Intet is gone already (CR 611.2b).
fn dream(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let asker = g.item_asker(item, you);
    if g.may_pay(asker, item.object, cost("{2}{U}"), &PAY)? {
        g.end_sentence();
        let grant = PlayGrant { instead: Some(ManaCost::ZERO), lands: true, expiry: Expiry::WhileOnBattlefield(item.object), ..PlayGrant::CAST };
        library::exile_top_face_down_may_look_and_play(g, you, 1, you, grant);
    }
    Ok(())
}

// Flying is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        dream,
        "Whenever Intet deals combat damage to a player, you may pay {2}{U}. If you do, exile the top card of your library face down. You may look at that card for as long as it remains exiled. You may play that card without paying its mana cost for as long as Intet remains on the battlefield.",
    )],
    ..oracle::INTET_THE_DREAMER
};
