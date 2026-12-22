use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, targets};
use cantrip_oracle as oracle;

/// "Target player draws two cards" (CR 121.1, 115.1).
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws(g, item, 0, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Ley Weaver",
            "Partner with Ley Weaver (When this creature enters, target player may put Ley Weaver into their hand from their library, then shuffle.)"
        ),
        ability(cost("{5}{U}{U}"), draw_two, "{5}{U}{U}: Target player draws two cards.").targets(&[targets::PLAYER]),
    ],
    ..oracle::LORE_WEAVER
};
