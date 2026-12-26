use cantrip_api::*;
use cantrip_mechanics::{Declined, effects, half_life_rounded_up, triggers};
use cantrip_oracle as oracle;

/// "Any player may pay half their life, rounded up. If a player does, counter Temporal Extortion" (CR 118.12, 119.4, 107.1a): each player in turn
/// order, half of the life they have as they are asked. The players after one who pays are asked all the same (the 2007-02-01 ruling), in
/// words that say what paying still does.
fn any_player_may_pay_half_their_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::any_player_may(
        g,
        item,
        |g, player| {
            let wording = Wording::chosen(&PAY, Target::Object(item.object), words);
            let half = half_life_rounded_up(g, player);
            g.may_pay_worded(g.item_asker(item, player), item.object, half, wording)
        },
        |g, item| {
            g.counter(item.object);
            Ok(())
        },
    )
}

/// What paying does as the payment is asked: this is a spell, never an ability.
fn words(g: &dyn Game, spell: Target, question: &'static Question) -> &'static Question {
    match Declined::now(g, spell) {
        Declined::Countered | Declined::AbilityCountered => question,
        Declined::CantBeCountered | Declined::AbilityCantBeCountered => &PAY_UNCOUNTERABLE,
        Declined::NothingLeft => &PAY_NOTHING_LEFT,
    }
}

static PAY: Question = Question::new("Pay", "pay half your life, rounded up, to counter {subject}?", "", "Pay the life", "Don't pay").no_default();

static PAY_UNCOUNTERABLE: Question =
    Question::new("Pay", "pay half your life, rounded up? {subject} can't be countered", "Paying counters nothing", "Pay the life", "Don't pay").no_default();

static PAY_NOTHING_LEFT: Question =
    Question::new("Pay", "pay half your life, rounded up? There is nothing left to counter", "Paying counters nothing", "Pay the life", "Don't pay").no_default();

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::take_an_extra_turn),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        any_player_may_pay_half_their_life,
        "When you cast this spell, any player may pay half their life, rounded up. If a player does, counter Temporal Extortion.",
    )],
    ..oracle::TEMPORAL_EXTORTION
};
