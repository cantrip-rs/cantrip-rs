use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks the player with the most life or tied for most life, it can't be blocked this turn." The
/// life totals are compared as the attack is declared (`triggers::this_attacks_the_player_with_the_most_life`, the same
/// condition as Preacher of the Schism and Dethrone): a planeswalker is not a player, so attacking one does not trigger it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::this_attacks_the_player_with_the_most_life),
        effects::this_cant_be_blocked_this_turn,
        "Whenever this creature attacks the player with the most life or tied for most life, it can't be blocked this turn.",
    )],
    ..oracle::UNDERCOVER_BUTLER
};
