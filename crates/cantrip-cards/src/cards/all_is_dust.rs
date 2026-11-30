use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player sacrifices all permanents they control that are one or more colors." A permanent is one or more colors
/// unless it is colorless (CR 105.2, 105.2c), its colors read through the layers as the spell resolves: a land, a
/// face-down permanent or an artifact with no colored mana symbol is colorless unless an effect gives it a color. Each
/// player sacrifices their own (CR 701.21a), every player's at the same time (CR 101.4), so every leaves-the-battlefield
/// ability sees all of them leave together.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let colored: Vec<(PlayerId, ObjectId)> = g
        .state()
        .apnap()
        .flat_map(|player| g.permanents_of(player).into_iter().map(move |id| (player, id)))
        .filter(|&(_, id)| !g.chars(id).colors.is_empty())
        .collect();
    g.sacrifice_each(&colored);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ALL_IS_DUST };
