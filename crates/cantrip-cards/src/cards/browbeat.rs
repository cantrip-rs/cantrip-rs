use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const TAKE_DAMAGE: Question = Question::new("TakeDamage", "have Browbeat deal 5 damage to you?", "", "Take 5 damage", "Don't").no_default();

/// "Any player may have Browbeat deal 5 damage to them. If no one does, target player draws three cards." (CR 101.4, 608.2c-d): every
/// player is asked, in turn order from the active player, and takes the damage as soon as they say yes.
fn any_player_takes_5_or_target_draws_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let anyone_took_it = effects::any_player_may_take_damage::<5>(g, item, &TAKE_DAMAGE)?;
    g.end_sentence();
    if !anyone_took_it {
        effects::first_target_player_draws::<3>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], any_player_takes_5_or_target_draws_three), ..oracle::BROWBEAT };
