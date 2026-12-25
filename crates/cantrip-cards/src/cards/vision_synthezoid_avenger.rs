use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Choose one" (CR 603.3c, 700.2): the mode is chosen as the ability is put on the stack.
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_this, "Put a +1/+1 counter on Vision."),
    mode(effects::this_phases_out, "Vision phases out."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        when(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_on_a_turn_not_theirs),
        &MODAL,
        "Whenever a player casts a spell, if it isn't that player's turn, choose one \u{2014}\n\u{2022} Put a +1/+1 counter on Vision.\n\u{2022} Vision phases out.",
    )],
    ..oracle::VISION_SYNTHEZOID_AVENGER
};
