use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::{grant_delayed_ability, plus_pt}, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Monster Role token attached to up to one target attacking creature." (CR 111.10k, 303.7): the granted trigger is the
/// enchanted creature's, so its controller makes the Role. With no target chosen, no Role is created (CR 115.6).
fn create_monster_role(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_role_on_first_target(g, item, &tokens::MONSTER_ROLE)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::return_what_it_became_to_hand,
        "When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.",
    )],
    delayed: &[triggered(
        triggers::THIS_ATTACKS,
        create_monster_role,
        "Whenever this creature attacks, create a Monster Role token attached to up to one target attacking creature.",
    )
    .targets(&[targets::ATTACKING_CREATURE.optional()])],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<5, 5>, "Enchanted creature gets +5/+5."),
        static_ability(
            Layer::Ability,
            attached_object,
            grant_delayed_ability,
            "Enchanted creature has \"Whenever this creature attacks, create a Monster Role token attached to up to one target attacking creature.\"",
        ),
    ],
    ..oracle::GIANT_INHERITANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::MONSTER_ROLE];
