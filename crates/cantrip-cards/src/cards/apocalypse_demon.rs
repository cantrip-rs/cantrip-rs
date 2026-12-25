use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

static PAY_QUESTION: Question = Question::new("Pay", "sacrifice another creature, or tap {subject}?", "", "Sacrifice a creature", "Tap {subject}").no_default();

/// "At the beginning of your upkeep, tap this creature unless you sacrifice another creature." (CR 118.12a, 701.21a, 701.26a): the
/// controller may sacrifice another creature they control, and with none to sacrifice they are not asked (CR 118.3); otherwise the
/// Demon taps.
fn tap_unless_you_sacrifice_another_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let another_creature = sacrifice(1, targets::filters::another_creature);
    if !g.may_pay(g.item_asker(item, item.controller), item.object, another_creature, &PAY_QUESTION)? {
        g.tap(item.object);
    }
    Ok(())
}

/// "Apocalypse Demon's power and toughness are each equal to the number of cards in your graveyard" (CR 604.3, 613.4a):
/// characteristic-defining, and "your" is its controller's graveyard (CR 109.5).
fn power_and_toughness_are_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let cards = q.state().graveyard_cards(q.controller(source)).count() as i32;
    chars.power = Some(cards);
    chars.toughness = Some(cards);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        tap_unless_you_sacrifice_another_creature,
        "At the beginning of your upkeep, tap this creature unless you sacrifice another creature.",
    )],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_cards_in_your_graveyard,
        "Apocalypse Demon's power and toughness are each equal to the number of cards in your graveyard.",
    )
    .lost_pt(0, 0)],
    ..oracle::APOCALYPSE_DEMON
};
