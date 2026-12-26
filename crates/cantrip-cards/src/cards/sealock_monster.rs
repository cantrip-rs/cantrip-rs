use cantrip_api::*;
use cantrip_mechanics::{lands, monstrosity, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature becomes monstrous, target land becomes an Island in addition to its other types" (CR 305.7, 611.2c): the land
/// the trigger's target, with the Island subtype added for good. "Island" is read through the source's words (CR 612.2).
fn land_becomes_an_island(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let island = g.words(item.object).subtype(Subtype::Island);
    g.add_effect(item.object, land, EffectKind::AddSubtype(island), Duration::Indefinite);
    Ok(())
}

const MONSTROSITY: &str = "{5}{U}{U}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, target land becomes an Island in addition to its other types.";

pub static CARD: CardDef = CardDef {
    // "This creature can't attack unless defending player controls an Island" (CR 508.1c).
    attack_rules: &[lands::attack_rule_defender_controls::<{ lands::sub(Subtype::Island) }>],
    abilities: &[
        ability(cost("{5}{U}{U}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, land_becomes_an_island, TRIGGER).targets(&[targets::LAND]),
    ],
    ..oracle::SEALOCK_MONSTER
};
