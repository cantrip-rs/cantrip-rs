use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{library, lands};
use cantrip_oracle as oracle;

/// "Each player loses 3 life." (CR 119.3, 101.4): every player still in the game loses 3 together, in turn order from the
/// active player.
fn each_player_loses_3_life(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> = g.state().apnap().map(|p| (p, 3)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, each_player_loses_3_life, "When this creature enters, each player loses 3 life."),
        ability(
            cost("{3}, {T}"),
            library::search_for_a_subtype_permanent_to_battlefield::<{ lands::sub(Subtype::Mercenary) }, 3>,
            "{3}, {T}: Search your library for a Mercenary permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::RATHI_FIEND
};
