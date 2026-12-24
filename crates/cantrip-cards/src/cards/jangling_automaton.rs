use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Untap all creatures defending player controls." (CR 701.26b, 508.5): all at once, and no other opponent's.
fn untap_the_defending_players_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_defending_player_controls(g, item.object);
    g.untap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        untap_the_defending_players_creatures,
        "Whenever this creature attacks, untap all creatures defending player controls.",
    )],
    ..oracle::JANGLING_AUTOMATON
};
