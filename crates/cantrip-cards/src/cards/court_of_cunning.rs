use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers::{THIS_ENTERS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, any number of target players each mill two cards. If you're the monarch, each of those players
/// mills ten cards instead." The count is read as the ability resolves, by its controller (CR 608.2c): an effect's condition, not an
/// intervening "if" (CR 603.4). The targets are chosen as the trigger goes on the stack (CR 603.3d).
fn mill_two_or_ten_when_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = if g.state().player(item.controller).monarch { 10 } else { 2 };
    library::each_target_player_mills(g, item, cards)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this enchantment enters, you become the monarch."),
        triggered(YOUR_UPKEEP, mill_two_or_ten_when_monarch, "At the beginning of your upkeep, any number of target players each mill two cards. If you're the monarch, each of those players mills ten cards instead.")
            .targets(&[targets::PLAYER.between(0, TargetSpec::ANY_NUMBER).labelled("Players who each mill")]),
    ],
    ..oracle::COURT_OF_CUNNING
};
