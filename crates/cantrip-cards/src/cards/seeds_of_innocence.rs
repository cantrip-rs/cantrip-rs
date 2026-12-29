use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all artifacts. They can't be regenerated. The controller of each of those artifacts gains life equal to its mana
/// value." (CR 701.8a, 701.19c, 608.2c, 608.2h): "those artifacts" are all the artifacts the first sentence names, one left
/// on the battlefield by indestructible too (CR 702.12b). Each is read where it is now, or as it last existed there once
/// destroyed, its controller and its mana value. The gains happen at once, a player's as one total.
fn seeds(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let artifacts: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Artifact)).collect();
    g.destroy_all_no_regen(&artifacts);
    g.end_sentence();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let gains: Vec<Together> = players
        .into_iter()
        .filter_map(|player| {
            let amount: u32 = artifacts.iter().filter(|&&id| g.controller(id) == player).map(|&id| g.mana_value(id)).sum();
            (amount > 0).then_some(Together::Life { player, amount: amount as i32 })
        })
        .collect();
    g.together(&gains);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], seeds), ..oracle::SEEDS_OF_INNOCENCE };
