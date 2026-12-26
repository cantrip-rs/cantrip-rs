use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

fn animate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let until_your_next_upkeep = Duration::UntilNextStepOf { step: Step::Upkeep, player: Some(item.controller) };
    effects::first_target_becomes_a_creature_the_size_of_its_mana_value(g, item, until_your_next_upkeep);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, animate, "{T}: Until your next upkeep, target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value.")
            .targets(&[targets::NONCREATURE_ARTIFACT]),
    ],
    ..oracle::XENIC_POLTERGEIST
};
