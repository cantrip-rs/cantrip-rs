use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets, triggers};
use cantrip_oracle as oracle;

fn two_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)
}

/// "At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, ...": the "if" is asked as the upkeep
/// begins and again as the ability resolves (CR 603.4).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_OPPONENTS_UPKEEP,
            two_to_that_player,
            "At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, Davriel deals 2 damage to them.",
        )
        .condition(hand::active_player_has_one_or_fewer_cards),
        ability(loyalty(-1), effects::target_player_discards::<1>, "\u{2212}1: Target player discards a card.").targets(&[targets::PLAYER]),
    ],
    ..oracle::DAVRIEL_ROGUE_SHADOWMAGE
};
