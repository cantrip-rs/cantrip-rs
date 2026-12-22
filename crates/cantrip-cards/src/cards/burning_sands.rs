use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// That creature's last controller sacrifices a land (CR 608.2h, 701.21a).
fn sacrifice_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if !g.state().in_game(player) {
        return Ok(());
    }
    cantrip_mechanics::sacrifice_chosen(g, player, item.object, 1, |c| c.is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_DIES,
            sacrifice_land,
            "Whenever a creature dies, that creature's controller sacrifices a land of their choice.",
        ),
    ],
    ..oracle::BURNING_SANDS
};
