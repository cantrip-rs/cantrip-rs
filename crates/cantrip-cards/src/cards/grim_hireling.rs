use cantrip_api::*;
use cantrip_mechanics::{pump, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-X until end of turn" (CR 611.2a, 608.2h): X is the number of Treasures sacrificed as the cost,
/// announced with the cost (CR 107.3a). With the target illegal the core does not resolve the ability (CR 608.2b).
fn target_creature_gets_minus_x_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = item.x as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Once for each player dealt combat damage by one or more of them (CR 603.2c, 510.2), not once for the whole combat.
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            tokens::create_two_treasures,
            "Whenever one or more creatures you control deal combat damage to a player, create two Treasure tokens.",
        )
        .sums_per_subject(),
        ability(
            cost("{B}").and(measured(&pay::chosen::SACRIFICE, targets::filters::treasure)),
            target_creature_gets_minus_x_x,
            "{B}, Sacrifice X Treasures: Target creature gets -X/-X until end of turn. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE])
        .sorcery_speed(),
    ],
    ..oracle::GRIM_HIRELING
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
