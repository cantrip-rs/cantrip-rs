use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "You gain life equal to the sacrificed creature's toughness." (CR 119.3, 608.2h): the creature the additional cost sacrificed,
/// as it last existed on the battlefield. A toughness of 0 or less gains no life (CR 107.1b).
fn gain_life_equal_to_the_sacrificed_creatures_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let toughness = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0))
        .next().map_or(0, |creature| g.chars(creature).toughness.unwrap_or(0));
    g.gain_life(item.controller, toughness.max(0));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_life_equal_to_the_sacrificed_creatures_toughness),
    // "As an additional cost to cast this spell, sacrifice a creature." (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    // "Buyback {2} ..." (CR 702.27a): BUYBACK sends the card to its owner's hand when the buyback cost is paid.
    kicker: kicker(mana("{2}")),
    replacements: &[BUYBACK],
    ..oracle::WORTHY_CAUSE
};
