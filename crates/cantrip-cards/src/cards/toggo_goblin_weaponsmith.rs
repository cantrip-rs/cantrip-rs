use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::{damage_target, targets, tokens, triggers};
use cantrip_oracle as oracle;

const ROCK_GRANT: &str = "Equipped creature has \"{1}, {T}, Sacrifice Rock: This creature deals 2 damage to any target.\"";

/// "This creature deals 2 damage to any target" (CR 120.1): the source is the creature with the ability, not the Rock (ruling).
fn creature_deals_two_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 2);
    Ok(())
}

/// The colorless Equipment artifact token named Rock. "Sacrifice Rock" in the ability it gives (CR 118.3, 201.5a) is the Rock that
/// gave it.
pub static ROCK: CardDef = CardDef {
    name: "Rock",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Equipment]),
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    delayed: &[ability(cost("{1}, {T}").and(SACRIFICE_GIVER), creature_deals_two_damage, "{1}, {T}, Sacrifice Rock: This creature deals 2 damage to any target.")
        .targets(&[targets::ANY])],
    statics: &[static_ability(Layer::Ability, attached_object, has_delayed_ability::<0>, ROCK_GRANT)],
    text: "Equipped creature has \"{1}, {T}, Sacrifice Rock: This creature deals 2 damage to any target.\"\nEquip {1}",
    ..CardDef::BLANK
};

/// "Landfall — Whenever a land you control enters, create a colorless Equipment artifact token named Rock ..." (CR 111.1).
fn create_a_rock(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ROCK, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        create_a_rock,
        "Landfall \u{2014} Whenever a land you control enters, create a colorless Equipment artifact token named Rock with \"Equipped creature has '{1}, {T}, Sacrifice Rock: This creature deals 2 damage to any target'\" and equip {1}.",
    )],
    ..oracle::TOGGO_GOBLIN_WEAPONSMITH
};

pub static EXTRA: &[&CardDef] = &[&ROCK];
