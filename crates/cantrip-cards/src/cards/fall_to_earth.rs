use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

/// "Exile target creature. Each player gains 3 life." If the creature is no longer a legal target the spell does not resolve (CR 608.2b),
/// and no life is gained.
fn exile_and_each_player_gains_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target(g, item)?;
    let gains: Vec<Together> = g.state().apnap().map(|player| Together::Life { player, amount: 3 }).collect();
    g.together(&gains);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_and_each_player_gains_3),
    abilities: &[typecycling::basic_landcycling(mana("{2}"), "Basic landcycling {2}")],
    ..oracle::FALL_TO_EARTH
};
