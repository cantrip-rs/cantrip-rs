use cantrip_api::*;
use cantrip_mechanics::{backup, library, library::Rest, triggers};
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed abilities below it, trample
/// (CR 702.19a) and the damage look, until end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[Keyword::Trample], Some(0))
}

/// "Look at that many cards from the top of your library" (CR 510.2, 608.2c): the amount is the combat damage this creature dealt to
/// the player or battle that is the trigger's subject (`StackItem::matched_damage_amount`). Each card looked at is put on the bottom
/// in a random order unless a creature or land card is revealed and put into hand (at most one).
fn look_at_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = item.matched_damage_amount() as usize;
    library::look_at_top(
        g,
        item.controller,
        item.object,
        count,
        (0, 1),
        true,
        |chars| chars.is(CardType::Creature) || chars.is(CardType::Land),
        Rest::BottomRandom,
    )?;
    Ok(())
}

const LOOK: AbilityDef = triggered(
    triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT,
    look_at_that_many,
    "Whenever this creature deals combat damage to a player or battle, look at that many cards from the top of your library. You may reveal a creature or land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
)
.damage_amount();

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following abilities until end of turn.", backup), LOOK],
    delayed: &[LOOK],
    ..oracle::DOOMSKAR_WARRIOR
};
