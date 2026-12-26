use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the
/// bottom of your library in a random order." (CR 701.20a, 401.4). With no creature card there, all of it is revealed and goes to
/// the bottom.
fn reveal_until_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_until_to_hand_rest_to_bottom(g, item.controller, &|q, card| q.chars(card).is(CardType::Creature));
    Ok(())
}

/// "Put X +1/+1 counters on target creature, where X is your life total. That creature gains trample until end of turn." (CR
/// 608.2c).
fn grow_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::your_life_total_in_plus_one_counters_on_target(g, item)?;
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::plus_one_counters_on_target::<2>, "+2: Put two +1/+1 counters on up to one target creature.")
            .targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(1),
            reveal_until_a_creature,
            "+1: Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order.",
        ),
        ability(
            loyalty(-11),
            grow_and_trample,
            "\u{2212}11: Put X +1/+1 counters on target creature, where X is your life total. That creature gains trample until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::AJANI_VALIANT_PROTECTOR
};
