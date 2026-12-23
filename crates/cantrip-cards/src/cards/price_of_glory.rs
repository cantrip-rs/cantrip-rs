use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Whenever a player taps a land for mana, if it's not that player's turn" (CR 603.2, 603.4): the land tapped for mana,
/// with the land as the subject, whenever the player who tapped it is not the active player. The turn cannot change while
/// the ability waits on the stack, so the check as it resolves holds whenever the check as it triggers does.
fn when_player_taps_land_for_mana_not_on_their_turn(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let (land, player, _) = mana::land_tapped_for_mana(q, event)?;
    if q.state().turn.active == player {
        return None;
    }
    Fired::about(Target::Object(land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TAPPED_FOR_MANA, when_player_taps_land_for_mana_not_on_their_turn),
        effects::destroy_subject,
        "Whenever a player taps a land for mana, if it's not that player's turn, destroy that land.",
    )],
    ..oracle::PRICE_OF_GLORY
};
