use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sorin Markov deals 2 damage to any target and you gain 2 life." (CR 120.3, 119.3)
fn drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 2, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), drain, "+2: Sorin Markov deals 2 damage to any target and you gain 2 life.").targets(&[targets::ANY]),
        ability(loyalty(-3), effects::target_player_life_total_becomes::<10>, "\u{2212}3: Target opponent's life total becomes 10.")
            .targets(&[targets::OPPONENT]),
        ability(loyalty(-7), effects::control_target_player_next_turn, "\u{2212}7: You control target player during that player's next turn.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::SORIN_MARKOV
};
