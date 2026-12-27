use cantrip_api::*;
use cantrip_mechanics::{library, players, select, targets};
use cantrip_oracle as oracle;

/// "Choose two target players. Each of them searches their library for a card, then shuffles and puts that card on top." (CR
/// 701.23d, 701.23i, 101.4, 608.2b): each target still legal finds a card, in turn order from the active player, the others knowing
/// it only as a card; then each shuffles and puts theirs on top (CR 701.24b). One whose library can't be searched still shuffles.
fn both_search_to_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let targeted = targets::legal_players(g, item);
    let searchers: Vec<PlayerId> = g.state().apnap().filter(|player| targeted.contains(player)).collect();
    let mut found = Vec::new();
    players::each_in_turn(g, &searchers, |g, player| {
        found.push((player, library::search(g, player, player, item.object, SearchDestination::TopOfLibrary, select::CARD)?));
        Ok(())
    })?;
    for (player, cards) in found {
        library::shuffle_and_put_on_top(g, player, &cards);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[TargetSpec { min: 2, max: 2, ..targets::PLAYER }], both_search_to_top),
    ..oracle::SCHEMING_SYMMETRY
};
