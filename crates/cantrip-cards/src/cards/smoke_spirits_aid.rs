use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The red Aura token named Smoke Blessing.
pub static SMOKE_BLESSING: CardDef = CardDef {
    name: "Smoke Blessing",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        it_damages_its_controller_and_you_create_a_treasure,
        "When enchanted creature dies, it deals 1 damage to its controller and you create a Treasure token.",
    )],
    text: "Enchant creature\nWhen enchanted creature dies, it deals 1 damage to its controller and you create a Treasure token.",
    ..CardDef::BLANK
};

/// "It deals 1 damage to its controller and you create a Treasure token": "it" is the creature that died, as it last existed on the
/// battlefield (CR 608.2h), its controller the one it had then; "you" is the Aura's controller.
fn it_damages_its_controller_and_you_create_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        g.damage(creature, Target::Player(g.controller(creature)), 1);
    }
    tokens::create_treasure(g, item.controller)
}

/// "For each of up to X target creatures, create a red Aura enchantment token named Smoke Blessing attached to that creature": all
/// together, none for a creature it can't enchant (the 2022-02-18 ruling, CR 303.4i).
fn bless_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    tokens::create_roles(g, &SMOKE_BLESSING, item.controller, &creatures)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::COUNTED)], bless_each_target),
    ..oracle::SMOKE_SPIRITS_AID
};

pub static EXTRA: &[&CardDef] = &[&SMOKE_BLESSING, &tokens::TREASURE];
