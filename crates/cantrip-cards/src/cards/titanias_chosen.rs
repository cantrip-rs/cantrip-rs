use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts a green spell" (CR 603.2, 601.2i): any player's green spell, the spell judged on the stack once cast,
/// so each one puts one counter on this creature (CR 122.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_of_color::<{ Color::Green as u8 }>),
        effects::plus_one_counter_on_this,
        "Whenever a player casts a green spell, put a +1/+1 counter on this creature.",
    )],
    ..oracle::TITANIAS_CHOSEN
};
