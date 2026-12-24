use cantrip_api::*;
use cantrip_mechanics::{convert, effects, living_metal::LIVING_METAL, monarch, more_than_meets_the_eye, targets, triggers};
use cantrip_oracle as oracle;

/// "That player becomes the monarch" (CR 726.1): the player dealt the damage.
fn that_player_becomes_the_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.become_monarch(player);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            that_player_becomes_the_monarch,
            "Whenever Starscream deals combat damage to a player, if there is no monarch, that player becomes the monarch.",
        )
        .condition(monarch::there_is_no_monarch),
        triggered(monarch::YOU_BECOME_THE_MONARCH, convert::convert_self, "Whenever you become the monarch, convert Starscream."),
    ],
    ..oracle::STARSCREAM_SEEKER_LEADER
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{2}{B}"), "More Than Meets the Eye {2}{B} (You may cast this card converted for {2}{B}.)")],
    abilities: &[
        triggered(triggers::YOU_DRAW_A_CARD, effects::target_player_loses_life::<2>, "Whenever you draw a card, if you're the monarch, target opponent loses 2 life.")
            .condition(monarch::you_are_the_monarch)
            .targets(&[targets::OPPONENT]),
        triggered(
            triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU,
            convert::convert_self,
            "Whenever one or more creatures deal combat damage to you, convert Starscream.",
        )
        .once_per_batch(),
    ],
    back: Some(&BACK),
    ..oracle::STARSCREAM_POWER_HUNGRY
};
