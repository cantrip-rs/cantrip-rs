use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, create a tapped Powerstone token for each other creature you control." (CR 111.10h, 603.6a) The count
/// is taken as the ability resolves: creatures its controller controls, not the Prospector itself and not an opponent's creature.
/// The Powerstones are made together, as one event (CR 603.2c).
fn powerstone_for_each_other_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&p| p != item.object && g.chars(p).is(CardType::Creature))
        .count() as u32;
    if others == 0 {
        return Ok(());
    }
    tokens::create_by_rule(g, item.controller, &tokens::POWERSTONE, others, true).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        powerstone_for_each_other_creature,
        "When this creature enters, create a tapped Powerstone token for each other creature you control.",
    )],
    ..oracle::GREAT_DESERT_PROSPECTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
