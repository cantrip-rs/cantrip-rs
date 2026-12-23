use cantrip_api::*;
use cantrip_mechanics::{encore, lands_you_control, pump, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it gets +1/+0 until end of turn for each land defending player controls" (CR 508.1, 611.2c): the
/// defending player of this creature's attack, counted as the ability resolves.
fn gets_plus_one_for_each_land_defending_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defender) = g.defending_player(item.object) else { return Ok(()) };
    let lands = lands_you_control(g, defender) as i32;
    pump(g, item.object, item.object, lands, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            gets_plus_one_for_each_land_defending_player_controls,
            "Whenever this creature attacks, it gets +1/+0 until end of turn for each land defending player controls.",
        ),
        encore::ability(
            mana("{4}{R}{R}"),
            "Encore {4}{R}{R} ({4}{R}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::COASTLINE_MARAUDERS
};
