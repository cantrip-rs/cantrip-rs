use cantrip_api::*;
use cantrip_mechanics::replacements::GAIN_THAT_MUCH_LIFE_PLUS_ONE;
use cantrip_mechanics::{class, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Class becomes level 3, return target creature card from your graveyard to the battlefield. You gain life equal to
/// that creature's toughness" (CR 110.2a, 119.3): the creature comes back under the Class's controller, and the life is its
/// toughness as the layers make it. A card that did not stay on the battlefield gains nothing.
fn return_creature_and_gain_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    if g.is_on_battlefield(creature) {
        effects::gain_life_equal_to_toughness_of(g, item.controller, creature)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        class::level_two("{3}{W}", "{3}{W}: Level 2"),
        triggered(
            triggers::YOU_GAIN_LIFE,
            effects::plus_one_counter_on_target,
            "Whenever you gain life, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL])
        .only_if(class::level_at_least::<2>),
        class::level_three("{4}{W}", "{4}{W}: Level 3"),
        triggered(
            class::BECOMES_LEVEL_THREE,
            return_creature_and_gain_its_toughness,
            "When this Class becomes level 3, return target creature card from your graveyard to the battlefield. You gain life equal to that creature's toughness.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    replacements: &[GAIN_THAT_MUCH_LIFE_PLUS_ONE],
    ..oracle::CLERIC_CLASS
};
