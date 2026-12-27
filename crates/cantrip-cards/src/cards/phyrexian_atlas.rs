use cantrip_api::*;
use cantrip_mechanics::{players::opponents_with_three_or_more_poison_counters, triggers::THIS_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "Each opponent who has three or more poison counters loses 1 life." (CR 119.3, 101.4): those who have three as this resolves
/// (CR 608.2h), all at once. "Corrupted" is an ability word (CR 207.2c), no condition on the trigger.
fn corrupted_opponents_lose_a_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> =
        opponents_with_three_or_more_poison_counters(g, item.controller).into_iter().map(|player| (player, 1)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        triggered(
            THIS_BECOMES_TAPPED,
            corrupted_opponents_lose_a_life,
            "Corrupted \u{2014} Whenever this artifact becomes tapped, each opponent who has three or more poison counters loses 1 life.",
        ),
    ],
    ..oracle::PHYREXIAN_ATLAS
};
