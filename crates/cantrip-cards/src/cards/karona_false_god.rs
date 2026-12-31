use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, pump, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each player's upkeep, that player untaps Karona and gains control of it" (CR 503.1a, 701.26b, 613.1b): the
/// upkeep player is the ability's subject, fixed as it triggers. The control change has no end, the next upkeep makes it again. Both
/// do nothing for Karona if it has left the battlefield (CR 400.7).
fn that_player_untaps_it_and_takes_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.untap(item.object);
    g.gain_control(item.object, item.object, player, Duration::Indefinite);
    Ok(())
}

/// "Creatures of the creature type of your choice get +3/+3 until end of turn" (CR 608.2d, 611.2c): the type is chosen as the ability
/// resolves, and the creatures are those of it then, whoever controls them.
fn creatures_of_a_type_get_bigger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).has_subtype(chosen)).collect();
    instruction(g, |g| {
        for creature in creatures {
            pump(g, item.object, creature, 3, 3);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_PLAYERS_UPKEEP,
            that_player_untaps_it_and_takes_it,
            "At the beginning of each player's upkeep, that player untaps Karona and gains control of it.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            creatures_of_a_type_get_bigger,
            "Whenever Karona attacks, creatures of the creature type of your choice get +3/+3 until end of turn.",
        ),
    ],
    ..oracle::KARONA_FALSE_GOD
};
