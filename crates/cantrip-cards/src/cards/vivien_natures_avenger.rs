use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a creature card" (CR 701.20a).
fn reveal_until_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_until_to_hand_rest_to_bottom(g, item.controller, &|q, id| q.chars(id).is(CardType::Creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::plus_one_counters_on_target::<3>, "+1: Put three +1/+1 counters on up to one target creature.")
            .targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(-1),
            reveal_until_a_creature,
            "\u{2212}1: Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order.",
        ),
        ability(
            loyalty(-6),
            effects::target_creature_gets_and_gains_trample::<10, 10>,
            "\u{2212}6: Target creature gets +10/+10 and gains trample until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::VIVIEN_NATURES_AVENGER
};
