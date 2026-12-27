use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, targets, threshold};
use cantrip_oracle as oracle;

/// "Target player sacrifices a land of their choice. Threshold — Each player sacrifices all lands they control instead if there are
/// seven or more cards in your graveyard." (CR 701.21a, 608.2c): the threshold is read as the spell resolves, before any land is
/// sacrificed. The player targeted on casting is still the spell's target. Under the threshold every land leaves
/// at once.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if threshold(g, item.controller) {
        // No choice is made, so every sacrifice happens at once (`Game::sacrifice_each`), not one player after another.
        let players: Vec<PlayerId> = g.state().apnap().collect();
        let mut sacrifices: Vec<(PlayerId, ObjectId)> = Vec::new();
        for player in players {
            let lands: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
            sacrifices.extend(lands.into_iter().map(|land| (player, land)));
        }
        g.sacrifice_each(&sacrifices);
    } else if let Some(player) = targets::player(g, item, 0) {
        sacrifice_chosen(g, player, item.object, 1, |c| c.is(CardType::Land))?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::EPICENTER };
