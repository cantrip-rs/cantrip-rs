use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "This creature deals damage equal to its power divided as you choose among any number of target creatures. Each of those
/// creatures deals damage equal to its power to this creature." The division is dealt first (CR 608.2c), then every target still
/// legal deals its damage back, all at once (CR 120.3).
fn divided_then_each_strikes_back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_divided_among_targets(g, item)?;
    g.end_sentence();
    let hits: Vec<(ObjectId, Target, u32)> = targets::legal_objects(g, item)
        .into_iter()
        .map(|creature| (creature, Target::Object(item.object), fight::damage_equal_to_power(g, creature)))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, divided_then_each_strikes_back, "{T}: This creature deals damage equal to its power divided as you choose among any number of target creatures. Each of those creatures deals damage equal to its power to this creature.")
            .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE }])
            .divide(fight::POWER_OF_THIS_DIVIDED),
    ],
    ..oracle::LIVING_INFERNO
};
