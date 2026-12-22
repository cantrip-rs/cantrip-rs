use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add {U}. This land deals 1 damage to you." A mana ability (CR 605.1a): the land adds the mana, then deals the damage
/// to its controller as the ability resolves - damage, which causes the loss of life (CR 120.3a) and can be prevented
/// (CR 615.1).
fn add_blue_and_hurt(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::U, 1);
    g.damage(asker.source, Target::Player(asker.controller), 1);
    Ok(())
}

/// "Target player draws three cards, then discards three cards."
fn draw_three_then_discard_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws_then_discards(g, item, 0, 3, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U).by(add_blue_and_hurt), "{T}: Add {U}. This land deals 1 damage to you."),
        // "Activate only if there are seven or more cards in your graveyard": a player can't begin to activate it otherwise
        // (CR 602.5), so the graveyard is counted before the costs are paid and this land, sacrificed as one, is not in it.
        ability(
            cost("{U}").and(TAP).and(SACRIFICE_THIS),
            draw_three_then_discard_three,
            "Threshold — {U}, {T}, Sacrifice this land: Target player draws three cards, then discards three cards. Activate only if there are seven or more cards in your graveyard.",
        )
        .targets(&[targets::PLAYER])
        .condition(cantrip_mechanics::you_have_threshold),
    ],
    ..oracle::CEPHALID_COLISEUM
};
