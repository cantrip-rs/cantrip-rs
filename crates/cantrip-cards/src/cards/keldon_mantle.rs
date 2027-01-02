use cantrip_api::*;
use cantrip_mechanics::{attach, effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "{G}: Enchanted creature gains trample until end of turn." (CR 611.2a, 702.19a), the same attachment rule as the pump.
fn enchanted_creature_gains_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach::enchanted_creature_gains_until_end_of_turn(g, item, Keyword::Trample);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}"), regenerate::enchanted_creature, "{B}: Regenerate enchanted creature."),
        ability(cost("{R}"), effects::attached_creature_gets::<1, 0>, "{R}: Enchanted creature gets +1/+0 until end of turn."),
        ability(cost("{G}"), enchanted_creature_gains_trample, "{G}: Enchanted creature gains trample until end of turn."),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::KELDON_MANTLE
};
