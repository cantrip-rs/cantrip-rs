use cantrip_api::*;
use cantrip_mechanics::{commander, effects, grant_flashback_to_each_instant_and_sorcery_card};
use cantrip_oracle as oracle;

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead" (CR 601.2b, 700.2): both are done in the
/// order printed (CR 608.2c), so the cards discarded for the first gain flashback from the second.
static MODAL: ModalDef = modes(&[
    mode(
        |g, item| {
            effects::each_player_may_discard_hand_and_draw_five(g, item)?;
            Ok(())
        },
        "Each player may discard their hand and draw five cards.",
    ),
    mode(
        grant_flashback_to_each_instant_and_sorcery_card,
        "Each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost.",
    ),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::WILL_OF_THE_JESKAI
};
