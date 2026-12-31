use cantrip_api::*;
use cantrip_mechanics::{lands, offering, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile target noncreature, nonland card from your graveyard. Create a 3/2 red and white Spirit creature token." (CR 607.2a,
/// 608.2b): the card is exiled with Quintorius. An illegal target means nothing happens, so no token is made.
fn exile_a_card_and_make_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile_with(&[card], g.linked(item), false);
    g.end_sentence();
    tokens::create_by_rule(g, item.controller, &tokens::SPIRIT_3_2_RED_WHITE, 1, false)?;
    Ok(())
}

/// "Target card exiled with Quintorius" (CR 607.2a): by this Quintorius, as it is now (CR 400.7).
fn card_exiled_with_this(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.exiled_with(q.linked_to(asker)).contains(&id))
}

/// "Choose target card exiled with Quintorius. You may cast that card this turn without paying its mana cost. If that spell would
/// be put into a graveyard, put it on the bottom of its owner's library instead." (CR 118.9, 611.2a, 614.1a): a
/// permission that lasts the turn, used later with the timing the card has (the rulings).
fn it_may_be_cast_free_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, exile_instead: ExileInstead::BottomOfLibrary, ..PlayGrant::CAST };
    g.allow_play(card, item.controller, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            exile_a_card_and_make_a_spirit,
            "At the beginning of your end step, exile target noncreature, nonland card from your graveyard. Create a 3/2 red and white Spirit creature token.",
        )
        .targets(&[target(targets::noncreature_nonland_card_in_your_graveyard)]),
        ability(
            cost("{1}{R}{W}").and(TAP).and(sacrifice(1, offering::of_subtype::<{ lands::sub(Subtype::Spirit) }>)),
            it_may_be_cast_free_this_turn,
            "{1}{R}{W}, {T}, Sacrifice a Spirit: Choose target card exiled with Quintorius. You may cast that card this turn without paying its mana cost. If that spell would be put into a graveyard, put it on the bottom of its owner's library instead.",
        )
        .targets(&[target(card_exiled_with_this)]),
    ],
    ..oracle::QUINTORIUS_LOREMASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_3_2_RED_WHITE];
