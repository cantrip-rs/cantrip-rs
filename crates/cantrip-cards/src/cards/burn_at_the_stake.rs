use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "Burn at the Stake deals damage to any target equal to three times the number of creatures tapped this way." (CR 601.2h,
/// 608.2h): the creatures the cost tapped, however they have fared since. The number is a player's, so the arithmetic is plain.
fn burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).count();
    damage_target(g, item, 0, 3 * tapped as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, tap any number of untapped creatures you control." A creature that came under
    // your control this turn can be tapped so: it is no {T} (CR 302.6, 601.2b).
    additional_cost: Some(tap_x_untapped(targets::filters::creature)),
    spell: spell(&[targets::ANY], burn),
    ..oracle::BURN_AT_THE_STAKE
};
