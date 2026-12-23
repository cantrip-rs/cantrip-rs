use cantrip_api::*;
use cantrip_mechanics::{effects, targets, top_of_library};
use cantrip_oracle as oracle;

const PUT_INTO_GRAVEYARD: Question = Question::new(
    "PutTopIntoGraveyard",
    "put it into that player's graveyard?",
    "The card you looked at stays on top of that player's library if you don't",
    "Put it into the graveyard",
    "Leave it on top",
);

/// "{2}, {T}: Look at the top card of target player's library. You may put that card into that player's graveyard." (CR 608.2b,
/// 118.3). The controller of the ability looks at the card, and may put it into its owner's graveyard, the target's, leaving it
/// on top otherwise. An empty library has nothing to look at, and the question is not asked.
fn look_at_top_may_put_in_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(&top) = top_of_library(g, player, 1).first() else { return Ok(()) };
    g.look_at(item.controller, &[top]);
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&PUT_INTO_GRAVEYARD))? {
        g.put_into_graveyard(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP),
        look_at_top_may_put_in_graveyard,
        "{2}, {T}: Look at the top card of target player's library. You may put that card into that player's graveyard.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::LURKING_INFORMANT
};
