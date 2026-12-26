use cantrip_api::*;
use cantrip_mechanics::triggers::{self, DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Whenever you play a card from exile" (CR 701.18b, 603.2): a land played or a spell cast from there. A copy of a card cast from
/// exile (Isochron Scepter's) is a spell but no card (CR 108.2, 707.12), so it is not one.
fn you_play_a_card_from_exile(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if !q.obj(*spell).is_card() => None,
        _ => triggers::you_play_a_land_or_cast_a_spell_from_exile(q, me, event),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), you_play_a_card_from_exile),
            effects::this_gains_indestructible,
            "Whenever you play a card from exile, Klaw gains indestructible until end of turn.",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            library::exile_that_players_top_card_face_down_may_play_it,
            "Whenever Klaw deals combat damage to a player, look at the top card of that player's library, then exile it face down. You may play it for as long as it remains exiled. Mana of any type can be spent to cast a spell this way.",
        ),
    ],
    ..oracle::KLAW_MASTER_OF_SOUND
};
