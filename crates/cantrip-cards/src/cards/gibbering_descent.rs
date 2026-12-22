use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

/// "That player loses 1 life and discards a card" (CR 119.3, 701.9b): the player whose upkeep it is, the trigger's subject.
fn that_player_loses_1_and_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_loses_life::<1>(g, item)?;
    effects::that_player_discards_a_card(g, item)
}

/// "Skip your upkeep step if you have no cards in hand" (CR 614.10, 500.11): asked as that step would begin.
fn your_hand_is_empty(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player == asker.controller && you_have_no_cards_in_hand(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        that_player_loses_1_and_discards,
        "At the beginning of each player's upkeep, that player loses 1 life and discards a card.",
    )],
    skip_steps: &[SkipStep { applies: your_hand_is_empty, step: Step::Upkeep }],
    madness: Some(mana("{2}{B}{B}")),
    ..oracle::GIBBERING_DESCENT
};
