use cantrip_api::*;
use cantrip_mechanics::{effects, exile_target_until_leaves, targets, triggers};
use cantrip_oracle as oracle;

static EXILE: Question = Question::new(
    "ExileWithColossalWhale",
    "exile the chosen creature?",
    "It returns under its owner's control when Colossal Whale leaves the battlefield",
    "Exile",
    "Don't exile",
);

/// "You may exile target creature defending player controls until this creature leaves the battlefield" (CR 608.2d, 610.3): nothing is
/// asked once this creature has left, as nothing would be exiled (CR 610.3b).
fn may_exile_until_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may_this_card(g, item, Purpose::Ask(&EXILE))? {
        exile_target_until_leaves(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_SUBJECT,
        may_exile_until_leaves,
        "Whenever this creature attacks, you may exile target creature defending player controls until this creature leaves the battlefield.",
    )
    .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    ..oracle::COLOSSAL_WHALE
};
