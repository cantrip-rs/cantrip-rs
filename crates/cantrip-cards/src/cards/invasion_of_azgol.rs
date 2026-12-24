use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, targets, triggers};
use cantrip_oracle as oracle;

fn creature_or_planeswalker(chars: &Chars) -> bool {
    chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)
}

/// "Target player sacrifices a creature or planeswalker of their choice and loses 1 life." (CR 701.21a, 119.3): the life is lost
/// whether or not there was a permanent to sacrifice (CR 609.3).
fn sacrifice_and_lose_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, creature_or_planeswalker)?;
    g.lose_life(player, 1);
    Ok(())
}

/// "Put a +1/+1 counter on this creature if a permanent was put into a graveyard from the battlefield this turn." (CR 608.2c):
/// asked only as the ability resolves, the "if" not following the trigger event (CR 603.4). Any player's permanent, a token
/// too (CR 111.7).
fn counter_if_a_permanent_was_put_into_a_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let query = EventQuery::kind(EventMask::ZONE_CHANGE).from(ZoneKind::Battlefield).to(ZoneKind::Graveyard).this_turn();
    if g.history().any(query) { effects::plus_one_counter_on_this(g, item) } else { Ok(()) }
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        counter_if_a_permanent_was_put_into_a_graveyard,
        "At the beginning of your end step, put a +1/+1 counter on this creature if a permanent was put into a graveyard from the battlefield this turn.",
    )],
    ..oracle::ASHEN_REAPER
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        sacrifice_and_lose_one,
        "When this Siege enters, target player sacrifices a creature or planeswalker of their choice and loses 1 life.",
    )
    .targets(&[targets::PLAYER])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_AZGOL
};
