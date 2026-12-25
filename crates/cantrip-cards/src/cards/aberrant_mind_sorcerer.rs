use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Then roll a d20. 1—9 | You may put that card on top of your library. 10—20 | Return that card to your hand." (CR 706.3): the
/// target is chosen as the ability goes on the stack, before the roll; a result the table has no row for does nothing.
fn psionic_spells(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::may_put_first_target_on_top_of_library(g, item),
        10..=20 => effects::return_first_target_to_hand(g, item),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        psionic_spells,
        "Psionic Spells \u{2014} When this creature enters, choose target instant or sorcery card in your graveyard, then roll a d20.\n1\u{2014}9 | You may put that card on top of your library.\n10\u{2014}20 | Return that card to your hand.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    ..oracle::ABERRANT_MIND_SORCERER
};
