use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, your_creatures};
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

fn golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GOLEM, 1)?;
    Ok(())
}

/// The 3/3 colorless Golem enchantment artifact creature token. Only this card makes it, so it is defined here.
pub static GOLEM: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Enchantment, CardType::Artifact, CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Golem)
};

/// "Creatures you control have haste" (CR 702.10, layer 6), and "{2}{R}, {T}, Sacrifice a land: Create a 3/3 colorless
/// Golem enchantment artifact creature token." The land is sacrificed as the cost is paid; Hammer taps as well (CR 602.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creatures, have_haste, "Creatures you control have haste.")],
    abilities: &[ability(
        cost("{2}{R}, {T}").and(sacrifice(1, targets::filters::land)),
        golem,
        "{2}{R}, {T}, Sacrifice a land: Create a 3/3 colorless Golem enchantment artifact creature token.",
    )],
    ..oracle::HAMMER_OF_PURPHOROS
};

pub static EXTRA: &[&CardDef] = &[&GOLEM];
