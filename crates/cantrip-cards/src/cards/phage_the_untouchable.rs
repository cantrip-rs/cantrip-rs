use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::history;
use cantrip_mechanics::triggers::{DEALS_COMBAT_DAMAGE_TO_A_CREATURE, DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If you didn't cast it from your hand" (CR 603.4, 601.2a, 109.5): the intervening "if" of the enters trigger, asked as Phage enters
/// and again as it resolves. A Phage put onto the battlefield without being cast (reanimated, put in play) was not cast from a hand.
fn you_didnt_cast_it_from_your_hand(q: &dyn Query, asker: &Asker) -> bool {
    !history::you_cast_it_from_your_hand(q, asker.source, asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_lose_the_game, "When Phage enters, if you didn't cast it from your hand, you lose the game.")
            .condition(you_didnt_cast_it_from_your_hand),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
            effects::destroy_subject_no_regen,
            "Whenever Phage deals combat damage to a creature, destroy that creature. It can't be regenerated.",
        ),
        triggered(DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT, effects::that_player_loses_the_game, "Whenever Phage deals combat damage to a player, that player loses the game."),
    ],
    ..oracle::PHAGE_THE_UNTOUCHABLE
};
