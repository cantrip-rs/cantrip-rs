use cantrip_api::*;
use cantrip_mechanics::{effects, snow};
use cantrip_oracle as oracle;

/// "Snow lands ... from the top of your library" (CR 305.1, 205.4g): the one card a land could be played from there is the top one, so
/// the permission to play lands holds while that card is snow.
fn the_top_card_is_snow(q: &dyn Query, asker: &Asker) -> bool {
    q.state().zone(Zone::library(asker.controller)).first().is_some_and(|&top| q.chars(top).supertypes.snow)
}

/// "Cast snow spells" (CR 601.3, 205.4g).
fn snow_spell(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    q.chars(card).supertypes.snow
}

const PAY: Question = Question::new("PayForCounter", "pay {cost} to put a +1/+1 counter on {subject}?", "One of {G}, {W} or {U}", "Pay {cost}", "Don't pay");

/// "You may pay {G}, {W}, or {U}. If you do, put a +1/+1 counter on Isu" (CR 118.12, 122.6): one of the three, once, each offered in the
/// printed order until one is paid.
fn may_pay_for_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for symbol in [cost("{G}"), cost("{W}"), cost("{U}")] {
        if g.may_pay(g.item_asker(item, item.controller), item.object, symbol, &PAY)? {
            return effects::plus_one_counter_on_this(g, item);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "You may look at the top card of your library any time" (CR 401.2), and "you may play snow lands and cast snow spells from the top
    // of your library" (CR 305.1, 601.3).
    play_rules: &[
        PlayRule::LookAtLibraryTop,
        PlayRule::While(the_top_card_is_snow, &[PlayRule::LibraryTopLands]),
        PlayRule::LibraryTopSpells(snow_spell, None),
    ],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, snow::another_snow_permanent_you_control_enters),
        may_pay_for_a_counter,
        "Whenever another snow permanent you control enters, you may pay {G}, {W}, or {U}. If you do, put a +1/+1 counter on Isu.",
    )],
    ..oracle::ISU_THE_ABOMINABLE
};
