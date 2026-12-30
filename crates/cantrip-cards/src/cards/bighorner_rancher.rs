use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power};
use cantrip_oracle as oracle;

/// "Add an amount of {G} equal to the greatest power among creatures you control" (CR 106.1b, 208.1): read as the mana is added; a
/// greatest power of 0 or less adds none (CR 107.1b).
fn add_green_for_the_greatest_power(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let greatest = greatest_power::among_creatures_you_control(g, asker.controller).max(0);
    g.add_mana(asker.controller, Mana::G, greatest as u32);
    Ok(())
}

/// "You gain life equal to the greatest toughness among other creatures you control" (CR 119.3, 608.2h): read as the ability
/// resolves; none above 0 is no life (CR 107.1b).
fn gain_life_equal_to_the_greatest_toughness_among_other_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = greatest_power::greatest_toughness_among_other_creatures_you_control(g, item.controller, item.object);
    effects::gain_life(g, item, greatest.max(0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G).by(add_green_for_the_greatest_power), "{T}: Add an amount of {G} equal to the greatest power among creatures you control."),
        ability(SACRIFICE_THIS, gain_life_equal_to_the_greatest_toughness_among_other_creatures, "Sacrifice this creature: You gain life equal to the greatest toughness among other creatures you control."),
    ],
    ..oracle::BIGHORNER_RANCHER
};
