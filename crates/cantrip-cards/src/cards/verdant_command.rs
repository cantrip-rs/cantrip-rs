use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target loyalty ability of a planeswalker" (CR 606.1, 113.7a): an activated ability on the stack with a loyalty cost,
/// whose source is a planeswalker, as it last existed if it has left the battlefield (CR 608.2h).
fn loyalty_ability_of_a_planeswalker(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Ability(serial) = t else { return false };
    q.state().stack.iter().any(|i| {
        i.serial == serial
            && i.kind == StackKind::Activated
            && q.activated_ability(i.ability).is_some_and(|def| def.is_loyalty_ability())
            && q.chars(i.object).is(CardType::Planeswalker)
    })
}

/// "Target player creates two tapped 1/1 green Squirrel creature tokens" (CR 111.2, 110.5b, 608.2b).
fn two_tapped_squirrels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create_tapped(g, player, &tokens::SQUIRREL, 2)?;
    Ok(())
}

/// "Counter target loyalty ability of a planeswalker" (CR 701.6a).
fn counter_loyalty_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_ability(g, item, 0);
    Ok(())
}

/// "Choose two", each mode once (CR 700.2d), performed in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(two_tapped_squirrels, "Target player creates two tapped 1/1 green Squirrel creature tokens.").targets(&[targets::PLAYER]),
    mode(counter_loyalty_ability, "Counter target loyalty ability of a planeswalker.").targets(&[target(loyalty_ability_of_a_planeswalker)]),
    mode(effects::exile_first_target, "Exile target card from a graveyard.").targets(&[targets::CARD_IN_A_GRAVEYARD]),
    mode(effects::target_player_gains::<3>, "Target player gains 3 life.").targets(&[targets::PLAYER]),
])
.choose(2, 2);

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::VERDANT_COMMAND };
