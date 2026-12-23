use cantrip_api::*;
use cantrip_mechanics::targets::filters::any;
use cantrip_mechanics::{encore, players, triggers};
use cantrip_oracle as oracle;

/// "You and defending player each discard a card or sacrifice a permanent. You draw a card for each land card put into a graveyard this
/// way" (CR 101.4, 508.5, 608.2c): you choose first, then the defending player, knowing your choice, and both are done together. Then
/// what came to a graveyard is counted by what it is there: a land token is no card, a card that was a land only on the battlefield is
/// none there, and one exiled instead was not put there (the ruling; CR 614.6).
fn each_gives_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut giving = vec![item.controller];
    giving.extend(g.defending_player(item.object).filter(|&defending| defending != item.controller));
    let mut chosen = Vec::new();
    players::each_in_turn(g, &giving, |g, player| players::must_sacrifice_or_discard(g, item, player, any, &mut chosen))?;
    g.together(&chosen);
    let mut lands = 0;
    for part in &chosen {
        let (Together::Sacrifice { permanent: given, .. } | Together::Discard { card: given }) = *part else { continue };
        lands += g
            .found_all_after_move(given)
            .into_iter()
            .filter(|&id| g.obj(id).zone.is(ZoneKind::Graveyard) && !g.obj(id).token && g.chars(id).is(CardType::Land))
            .count() as u32;
    }
    g.draw(item.controller, lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            each_gives_then_draw,
            "Whenever this creature attacks, you and defending player each discard a card or sacrifice a permanent. You draw a card for each land card put into a graveyard this way.",
        ),
        encore::ability(
            mana("{6}{B}{B}"),
            "Encore {6}{B}{B} ({6}{B}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    labels: &["Sacrifice a permanent", "Discard a card"],
    ..oracle::EUMIDIAN_WASTEWAKER
};
