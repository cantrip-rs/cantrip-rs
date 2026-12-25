use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Virtuous Role token attached to another target creature you control." (CR 111.10p, 303.7): the creature is the one
/// targeted when the trigger went on the stack; none is made if it is no longer one you control (CR 608.2b).
fn create_virtuous_role(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_role_on_first_target(g, item, &tokens::VIRTUOUS_ROLE)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            create_virtuous_role,
            "Whenever Ellivere enters or attacks, create a Virtuous Role token attached to another target creature you control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        // "Draw a card." (CR 121.1): one trigger per enchanted creature that dealt combat damage to a player.
        triggered(
            triggers::ENCHANTED_CREATURE_YOU_CONTROL_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::draw_a_card,
            "Whenever an enchanted creature you control deals combat damage to a player, draw a card.",
        ),
    ],
    ..oracle::ELLIVERE_OF_THE_WILD_COURT
};

pub static EXTRA: &[&CardDef] = &[&tokens::VIRTUOUS_ROLE];
