use cantrip_api::*;
use cantrip_mechanics::{hand, ninjutsu::ninjutsu, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "You may put an artifact card with mana value less than or equal to that damage from your hand onto the battlefield.":
/// "that damage" is the combat damage this creature dealt, the amount the trigger carried from its event (`matched_damage_amount`),
/// fixed before the ability resolves. The artifact is judged as a card in the hand (CR 107.3g: X is 0 there).
fn put_an_artifact_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let damage = item.matched_damage_amount();
    hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, c| {
        g.chars(c).is(CardType::Artifact) && g.mana_value(c) <= damage
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{1}{U}"),
            "Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            put_an_artifact_card,
            "Whenever this creature deals combat damage to a player, you may put an artifact card with mana value less than or equal to that damage from your hand onto the battlefield.",
        )
        .damage_amount(),
    ],
    ..oracle::COVERT_TECHNICIAN
};
