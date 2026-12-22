use cantrip_api::*;
use cantrip_mechanics::{effects, embalm, exile_target_until_leaves_effect, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileUntilLeaves",
    "exile the target until this creature leaves the battlefield?",
    "It returns to the battlefield when this creature leaves",
    "Exile it",
    "Don't",
);

/// "When this creature enters, you may exile target nonland permanent an opponent controls until this creature leaves the
/// battlefield" (CR 603.1, 610.3): the target is chosen as the ability goes on the stack, and the exile is asked as it
/// resolves; declining exiles nothing. If this creature has already left, nothing is exiled at all (CR 610.3b).
fn may_exile_until_this_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        exile_target_until_leaves_effect(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            may_exile_until_this_leaves,
            "When this creature enters, you may exile target nonland permanent an opponent controls until this creature leaves the battlefield.",
        )
        .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS]),
        embalm::ability(
            mana("{5}{W}"),
            "Embalm {5}{W} ({5}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Angel with no mana cost. Embalm only as a sorcery.)",
        ),
    ],
    ..oracle::ANGEL_OF_SANCTIONS
};
