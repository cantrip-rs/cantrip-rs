use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const TAKE_DAMAGE: Question = Question::new("TakeDamage", "have Browbeat deal 5 damage to you?", "", "Take 5 damage", "Don't").no_default();

/// "Any player may have Browbeat deal 5 damage to them. If no one does, target player draws three cards." (CR 101.4, 608.2c-d): every
/// player is asked, in turn order from the active player, and takes the damage as soon as they say yes.
fn any_player_takes_5_or_target_draws_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut anyone_took_it = false;
    let take_5 = |g: &mut dyn Game, player: PlayerId| {
        let takes = effects::ask_may(g, player, item.object, Purpose::Ask(&TAKE_DAMAGE))?;
        if takes {
            g.damage_together(&[(item.object, Target::Player(player), 5)]);
            anyone_took_it = true;
        }
        Ok(takes)
    };
    effects::any_player_may(g, item, take_5, |_, _| Ok(()))?;
    if !anyone_took_it {
        effects::first_target_player_draws::<3>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], any_player_takes_5_or_target_draws_three), ..oracle::BROWBEAT };
