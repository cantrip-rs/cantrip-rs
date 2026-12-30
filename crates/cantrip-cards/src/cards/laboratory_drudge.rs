use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Whether `player` activated an ability of a card in a graveyard this turn (CR 113.6, 602.1): one that functions from there, and of a
/// source that was no permanent as it was activated (`types` is empty for those) where it functions from the battlefield as well.
fn activated_from_a_graveyard(q: &dyn Query, player: PlayerId) -> bool {
    q.history().this_turn().iter().any(|r| match r.event {
        Event::AbilityActivated { ability, player: by, .. } if by == player => q.activated_ability(ability).is_some_and(|a| a.from == ZoneKind::Graveyard),
        _ => false,
    })
}

/// "Draw a card if you've cast a spell from a graveyard or activated an ability of a card in a graveyard this turn." (CR 608.2h): no
/// intervening "if", so it triggers each end step and asks only as it resolves (the ruling). Any player's graveyard will do.
fn draw_if_you_used_a_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cast = g.history().casts_by(you).any(|c| c.from == ZoneKind::Graveyard);
    if cast || activated_from_a_graveyard(g, you) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        draw_if_you_used_a_graveyard,
        "At the beginning of each end step, draw a card if you've cast a spell from a graveyard or activated an ability of a card in a graveyard this turn.",
    )],
    ..oracle::LABORATORY_DRUDGE
};
