use cantrip_api::*;
use cantrip_mechanics::{manifest, ninjutsu, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Treasure token and manifest the top card of that player's library" (CR 111.10a, 701.40a, 110.2a): the player dealt the
/// damage is the trigger's subject, and the card enters under this ability's controller's control.
fn treasure_and_manifest_from_that_players_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_treasure(g, item)?;
    if let Target::Player(player) = item.subject {
        manifest::manifest_top_of(g, item.controller, player)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu::ninjutsu(mana("{3}{B}"), "Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)"),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            treasure_and_manifest_from_that_players_library,
            "Whenever one or more creatures you control deal combat damage to a player, create a Treasure token and manifest the top card of that player's library.",
        )
        .sums_per_subject(),
    ],
    ..oracle::OROCHI_SOUL_REAVER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
