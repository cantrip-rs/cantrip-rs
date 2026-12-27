use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "{B}, {T}: Tap target creature. This creature deals damage equal to its power to that creature." The creature is tapped as this
/// resolves if still a legal target, checked once, before the tap may give it hexproof (CR 608.2b); then this creature deals damage equal to its power to it, read then (CR 608.2h).
fn tap_it_then_deal_damage_equal_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    effects::tap_targets(g, item)?;
    g.end_sentence();
    fight::bite(g, item.object, target);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}").and(TAP), tap_it_then_deal_damage_equal_power, "{B}, {T}: Tap target creature. This creature deals damage equal to its power to that creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::ABYSSAL_HUNTER
};
