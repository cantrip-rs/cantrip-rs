use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::select::{self, part};
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER;
use cantrip_oracle as oracle;

/// "A creature card or Garruk planeswalker card": a creature card, or a planeswalker card with the subtype Garruk, whatever
/// its name is (CR 205.3j).
fn creature_or_garruk_planeswalker(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.is(CardType::Creature) || (chars.is(CardType::Planeswalker) && chars.has_subtype(Subtype::Garruk))
    })
}

/// "Look at that many cards from the top of your library. You may reveal a creature card or Garruk planeswalker card from among them
/// and put it into your hand. Put the rest on the bottom of your library in a random order." The count is the combat damage dealt
/// (the trigger's matched amount); the chosen card goes to hand revealed, the rest go to the bottom at random (CR 401.4).
fn look_at_that_many_take_a_creature_or_garruk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(part(&(creature_or_garruk_planeswalker as SelectFn), 0, "")).called("creature or Garruk planeswalker");
    look_at_top_select(g, item.controller, item.object, item.matched_damage_amount() as usize, rule, true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // The content JSON's "Hexproof" is replaced: "hexproof from black" (CR 702.11d) is only the black part.
    keywords: Keywords::of(&[]),
    hexproof_from: HexproofFrom::color(Color::Black),
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER,
        look_at_that_many_take_a_creature_or_garruk,
        "Whenever this creature deals combat damage to a player or planeswalker, look at that many cards from the top of your library. You may reveal a creature card or Garruk planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )
    .damage_amount()],
    ..oracle::GARRUKS_HARBINGER
};
