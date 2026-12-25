use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets, triggers};
use cantrip_oracle as oracle;

/// "Detritivore's power and toughness are each equal to the number of nonbasic land cards in your opponents' graveyards."
/// (CR 604.3, 613.4a, 205.4a).
fn power_and_toughness_are_nonbasic_lands(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let cards = state.opponents(q.controller(source)).flat_map(|p| state.graveyard_cards(p));
    let count = cards.filter(|&card| q.chars(card).is(CardType::Land) && !q.chars(card).supertypes.basic).count() as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_nonbasic_lands,
        "Detritivore's power and toughness are each equal to the number of nonbasic land cards in your opponents' graveyards.",
    )
    .lost_pt(0, 0)],
    abilities: &[
        suspend::x_ability(mana("{X}{3}{R}"), "Suspend X\u{2014}{X}{3}{R}. X can't be 0."),
        triggered(
            triggers::TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE,
            effects::destroy_first_target,
            "Whenever a time counter is removed from this card while it's exiled, destroy target nonbasic land.",
        )
        .targets(&[targets::NONBASIC_LAND]),
    ],
    suspend: Some(SuspendDef { count: 0, cost: mana("{X}{3}{R}") }),
    x_cant_be_zero: true,
    ..oracle::DETRITIVORE
};
