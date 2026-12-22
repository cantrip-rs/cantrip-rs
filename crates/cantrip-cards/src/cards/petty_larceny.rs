use cantrip_api::*;
use cantrip_mechanics::{freerunning, library::exile_top_face_down_may_look_and_play, targets, tokens};
use cantrip_oracle as oracle;

/// "Look at the top two cards of target opponent's library and exile those cards face down. You may play those cards for as
/// long as they remain exiled, and mana of any type can be spent to cast them. Create a Treasure token." The exile, the play
/// permission and the any-type spending are the shared `exile_top_face_down_may_look_and_play` that Outrageous Robbery prints
/// with its X (CR 406.3, 609.4b); the permission lasts until the card leaves exile. If the target is no longer legal, the
/// whole spell does nothing and makes no Treasure (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let grant = PlayGrant { lands: true, any_type: true, ..PlayGrant::CAST };
    exile_top_face_down_may_look_and_play(g, opponent, 2, item.controller, grant);
    tokens::create(g, item.controller, &tokens::TREASURE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    ways: &[freerunning::way(mana("{1}{B}"), "Freerunning {1}{B}")],
    ..oracle::PETTY_LARCENY
};
