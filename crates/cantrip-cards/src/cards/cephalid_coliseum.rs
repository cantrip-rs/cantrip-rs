use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

/// "Target player draws three cards, then discards three cards."
fn draw_three_then_discard_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws_then_discards(g, item, 0, 3, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U).by(mana::add_and_hurt::<{ Mana::U as u8 }, 1, 1>), "{T}: Add {U}. This land deals 1 damage to you."),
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
