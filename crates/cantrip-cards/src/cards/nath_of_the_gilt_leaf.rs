use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("NathDiscard", "have target opponent discard a card at random?", "", "Discard at random", "Don't").no_default();

/// "you may have target opponent discard a card at random" (CR 603.5, 701.9b): the opponent is chosen as the trigger goes on the
/// stack, and its controller decides as it resolves.
fn may_have_target_opponent_discard_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::target_player_discards_at_random::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            may_have_target_opponent_discard_at_random,
            "At the beginning of your upkeep, you may have target opponent discard a card at random.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            triggers::AN_OPPONENT_DISCARDS,
            tokens::may_create_an_elf_warrior,
            "Whenever an opponent discards a card, you may create a 1/1 green Elf Warrior creature token.",
        ),
    ],
    ..oracle::NATH_OF_THE_GILT_LEAF
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
