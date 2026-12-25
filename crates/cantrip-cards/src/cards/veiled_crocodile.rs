use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::cards_in_hand;
use cantrip_oracle as oracle;

/// "When a player has no cards in hand" (CR 603.8, 402.1), a state: any player still in the game, this ability's controller among them.
fn a_player_has_no_cards_in_hand(q: &dyn Query, _: &Asker) -> bool {
    q.state().seats().any(|p| q.state().in_game(p) && cards_in_hand(q, p) == 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(
        a_player_has_no_cards_in_hand,
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(4, 4, &[Subtype::Crocodile])),
        "When a player has no cards in hand, if this permanent is an enchantment, it becomes a 4/4 Crocodile creature.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::VEILED_CROCODILE
};
