use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, top_of_library};
use cantrip_oracle as oracle;

/// "+1: Reveal the top card of your library. If it's a creature card, put it into your hand. Otherwise, put it on the bottom of
/// your library." (CR 701.20a): the card is revealed whatever it is, and an empty library reveals nothing.
fn reveal_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.reveal(you, &[top]);
    if g.chars(top).is(CardType::Creature) {
        g.return_to_hand_revealed(&[top]);
    } else {
        g.arrange_library(you, &[], &[top]);
    }
    Ok(())
}

/// "−7: Until end of turn, creatures you control gain "You may have this creature assign its combat damage as though it weren't
/// blocked."" (CR 611.2c, 510.1c): an ability of each creature you control as it resolves, which it can lose.
fn assign_as_though_unblocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_gain(g, item, &[Keyword::MayAssignDamageAsThoughUnblocked]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            reveal_top,
            "+1: Reveal the top card of your library. If it's a creature card, put it into your hand. Otherwise, put it on the bottom of your library.",
        ),
        ability(
            loyalty(-2),
            fight::first_target_bites_second,
            "\u{2212}2: Target creature you control deals damage equal to its power to another target creature.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN]),
        ability(
            loyalty(-7),
            assign_as_though_unblocked,
            "\u{2212}7: Until end of turn, creatures you control gain \"You may have this creature assign its combat damage as though it weren't blocked.\"",
        ),
    ],
    ..oracle::GARRUK_SAVAGE_HERALD
};
