use cantrip_api::*;
use cantrip_mechanics::{effects, jump_start};
use cantrip_oracle as oracle;

/// "You may planeswalk" is no question here: a player may planeswalk only during a Planechase game (CR 701.31a), which Cantrip
/// doesn't play, and in any other game nothing happens (the ruling).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::surveil_2_then_draw_a_card),
    exile_casts: &[jump_start::CAST],
    granted_replacements: &[jump_start::EXILED_AS_IT_LEAVES_THE_STACK],
    ..oracle::START_THE_TARDIS
};
