use cantrip_api::*;
use cantrip_mechanics::statics::{have_hexproof, itself_while_untapped};
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Whenever Dragonlord Ojutai deals combat damage to a player, look at the top three cards of your library. Put one of
/// them into your hand and the rest on the bottom of your library in any order." (CR 510.2, 401.4).
fn look_at_top_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 3, (1, 1), false, |_| true, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_untapped,
        have_hexproof,
        "Dragonlord Ojutai has hexproof as long as it's untapped. (It can't be the target of spells or abilities your opponents control.)",
    )],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        look_at_top_three,
        "Whenever Dragonlord Ojutai deals combat damage to a player, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.",
    )],
    ..oracle::DRAGONLORD_OJUTAI
};
