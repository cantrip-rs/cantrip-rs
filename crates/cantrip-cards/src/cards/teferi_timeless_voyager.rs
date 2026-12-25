use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Each creature target opponent controls phases out. Until the end of your next turn, they can't phase in." (CR 702.26b,
/// 611.2c): the creatures that phased out, held back through that player's untap steps until your next turn has ended.
fn banish(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(opponent).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    // The effect is put on them while they are still here to be given one.
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::CantPhaseIn, Duration::EndOfNextTurnOf(item.controller));
        }
        g.phase_out(&creatures);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), |g, item| effects::draw(g, item, 1), "+1: Draw a card."),
        ability(loyalty(-3), effects::put_first_target_on_top_of_library, "\u{2212}3: Put target creature on top of its owner's library.")
            .targets(&[targets::CREATURE]),
        ability(
            loyalty(-8),
            banish,
            "\u{2212}8: Each creature target opponent controls phases out. Until the end of your next turn, they can't phase in.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::TEFERI_TIMELESS_VOYAGER
};
