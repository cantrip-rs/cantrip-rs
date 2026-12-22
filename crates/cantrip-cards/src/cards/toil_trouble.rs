use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Target player draws two cards and loses 2 life." (CR 121.1, 119.3)
pub static TOIL: CardDef = CardDef { spell: spell(&[targets::PLAYER], effects::target_player_draws_and_loses_life::<2, 2>), ..oracle::TOIL };

/// "Trouble deals damage to target player equal to the number of cards in that player's hand." (CR 120.3): read as it resolves.
fn trouble(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = g.state().target(item, 0) else { return Ok(()) };
    let amount = effects::damage_for_cards_in_hand(&*g, player);
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static TROUBLE: CardDef = CardDef { spell: spell(&[targets::PLAYER], trouble), ..oracle::TROUBLE };

pub static CARD: CardDef = CardDef { split: Some((&TOIL, &TROUBLE)), fuse: true, ..oracle::TOIL_TROUBLE };
pub static EXTRA: &[&CardDef] = &[&TOIL, &TROUBLE];
