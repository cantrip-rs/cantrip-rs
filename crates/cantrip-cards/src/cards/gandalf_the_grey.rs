use cantrip_api::*;
use cantrip_mechanics::{choose, copy, effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "You may tap or untap target permanent" (CR 608.2d, 701.26): which, or neither, is chosen as the ability resolves.
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

/// "Choose one that hasn't been chosen" (CR 700.2, `history::mode_not_chosen_before`): a new Gandalf, cast again from the library, has
/// every mode again (CR 400.7).
static MODES: ModalDef = modes(&[
    mode(tap_or_untap, "You may tap or untap target permanent.").targets(&[targets::PERMANENT]),
    mode(
        |g, item| {
            effects::damage_each_opponent(g, item, 3);
            Ok(())
        },
        "Gandalf deals 3 damage to each opponent.",
    ),
    mode(copy::copy_target_spell, "Copy target instant or sorcery spell you control. You may choose new targets for the copy.")
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL]),
    mode(
        |g, item| {
            g.put_into_library(&[item.object], LibraryPlace::Top);
            Ok(())
        },
        "Put Gandalf on top of its owner's library.",
    ),
])
.allowed(history::mode_not_chosen_before);

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[modal_triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        &MODES,
        "Whenever you cast an instant or sorcery spell, choose one that hasn't been chosen \u{2014} You may tap or untap target permanent; or Gandalf deals 3 damage to each opponent; or copy target instant or sorcery spell you control. You may choose new targets for the copy; or put Gandalf on top of its owner's library.",
    )],
    ..oracle::GANDALF_THE_GREY
};
