use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Reveal the top three cards of your library. Put all nonland permanent cards revealed this way into your hand and the rest on
/// the bottom of your library in any order." (CR 701.20a, 110.4a, 401.4).
fn reveal_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_top_all_to_hand_rest_to_bottom_in_any_order(g, item, 3, &targets::is_nonland_permanent_card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            reveal_three,
            "+2: Reveal the top three cards of your library. Put all nonland permanent cards revealed this way into your hand and the rest on the bottom of your library in any order.",
        ),
        ability(
            loyalty(-2),
            effects::exile_first_target_its_controller_gains_its_power,
            "\u{2212}2: Exile target creature. Its controller gains life equal to its power.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            loyalty(-9),
            effects::counters_on_your_creatures_and_other_planeswalkers::<5>,
            "\u{2212}9: Put five +1/+1 counters on each creature you control and five loyalty counters on each other planeswalker you control.",
        ),
    ],
    ..oracle::AJANI_UNYIELDING
};
