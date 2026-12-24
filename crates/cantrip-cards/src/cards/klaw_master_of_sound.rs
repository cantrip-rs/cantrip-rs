use cantrip_api::*;
use cantrip_mechanics::triggers::{DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, YOU_PLAY_A_LAND_OR_CAST_A_SPELL_FROM_EXILE};
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Whenever Klaw deals combat damage to a player, look at the top card of that player's library, then exile it face down. You may
/// play it for as long as it remains exiled. Mana of any type can be spent to cast a spell this way" (CR 406.3, 601.3, 609.4b): the
/// damaged player is the trigger's subject, and the grant is Outrageous Robbery's (lands, any type of mana, until it leaves exile).
fn exile_that_players_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        let grant = PlayGrant { lands: true, any_type: true, ..PlayGrant::CAST };
        library::exile_top_face_down_may_look_and_play(g, player, 1, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_PLAY_A_LAND_OR_CAST_A_SPELL_FROM_EXILE,
            effects::this_gains_indestructible,
            "Whenever you play a card from exile, Klaw gains indestructible until end of turn.",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            exile_that_players_top_card,
            "Whenever Klaw deals combat damage to a player, look at the top card of that player's library, then exile it face down. You may play it for as long as it remains exiled. Mana of any type can be spent to cast a spell this way.",
        ),
    ],
    ..oracle::KLAW_MASTER_OF_SOUND
};
