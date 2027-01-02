use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::tokens::SOLDIER;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

/// "If you or a player you're attacking has the initiative" (CR 603.4, 727.1): asked as you attack and again as the ability
/// resolves. A creature attacking a planeswalker or battle attacks no player (CR 508.1b).
fn you_or_a_player_you_attack_has_the_initiative(q: &dyn Query, asker: &Asker) -> bool {
    let state = q.state();
    state.player(asker.controller).initiative
        || state.attackers.iter().any(|a| a.target.player().is_some_and(|p| state.player(p).initiative))
}

/// "You create two 1/1 white Soldier creature tokens that are tapped and attacking." (CR 508.4): their controller chooses what
/// each attacks as it enters.
fn soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let soldier = g.card_id(&SOLDIER);
    create_attacking_of_your_choice(g, item.controller, item.object, soldier, 2, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::take_the_initiative, "When this enchantment enters, you take the initiative."),
        triggered(
            triggers::YOU_ATTACK,
            soldiers,
            "Whenever you attack, if you or a player you're attacking has the initiative, you create two 1/1 white Soldier creature tokens that are tapped and attacking.",
        )
        .condition(you_or_a_player_you_attack_has_the_initiative),
    ],
    ..oracle::UNDERCELLAR_SWEEP
};

pub static EXTRA: &[&CardDef] = &[&SOLDIER, &UNDERCITY];
