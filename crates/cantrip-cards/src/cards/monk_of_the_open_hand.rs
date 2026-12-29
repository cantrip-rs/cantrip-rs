use cantrip_api::*;
use cantrip_mechanics::{effects, flurry};
use cantrip_oracle as oracle;

/// "Flurry of Blows — Whenever you cast your second spell each turn, put a +1/+1 counter on this creature." Flurry is an ability
/// word (CR 207.2c), and the trigger is an ordinary spell-cast trigger (CR 603.2). The spells its controller
/// cast earlier in the turn count, the Monk itself among them; the Monk cast as the second spell is not on the battlefield yet,
/// so it does not trigger itself.
pub static CARD: CardDef = CardDef {
    abilities: &[flurry::trigger("Flurry of Blows \u{2014} Whenever you cast your second spell each turn, put a +1/+1 counter on this creature.", effects::plus_one_counter_on_this)],
    ..oracle::MONK_OF_THE_OPEN_HAND
};
