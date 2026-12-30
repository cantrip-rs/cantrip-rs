use cantrip_api::*;
use cantrip_mechanics::replacements::{exile_instead_apply, opponents_nontoken_creature_would_die};
use cantrip_mechanics::triggers::YOU_GAIN_LIFE;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

const PAY_TWO_FOR_A_PEST: Question = Question::new("PayForPest", "pay {cost} to create a 1/1 black and green Pest?", "", "Pay {cost}", "Don't");
const PAY_ONE_FOR_COUNTERS: Question = Question::new("PayForCounters", "pay {cost} to put a +1/+1 counter on each creature you control?", "", "Pay {cost}", "Don't");

/// "If a nontoken creature an opponent controls would die, exile it instead. When you do, ...": the exile is the replacement
/// (CR 614.1a), and having done it, its controller gets the reflexive trigger (CR 603.12), one for each creature: each would
/// die on its own ("a nontoken creature").
fn exiled_this_way(g: &mut dyn Game, asker: &Asker, exiled: &[Replaced]) -> Vec<Together> {
    let me = g.card_id(&CARD);
    for _ in exiled {
        g.reflexive_trigger(asker.source, asker.controller, AbilityRef::delayed(me, 0), Target::None);
    }
    Vec::new()
}

/// "When you do, you may pay {2}. If you do, create a 1/1 black and green Pest creature token with 'When this token dies, you
/// gain 1 life.'" (CR 118.12): asked of the controller as the reflexive trigger resolves; the token is made only if the payment is made.
fn pay_for_a_pest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY_TWO_FOR_A_PEST)? {
        tokens::create(g, item.controller, &tokens::PEST, 1)?;
    }
    Ok(())
}

/// "Whenever you gain life, you may pay {1}. If you do, put a +1/+1 counter on each creature you control and those creatures
/// gain trample until end of turn." (CR 118.12, 611.2c).
fn pay_for_counters_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_ONE_FOR_COUNTERS)? {
        effects::plus_one_counter_on_each_creature_you_control_which_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>(g, item)?;
    }
    Ok(())
}

/// Lisette, Dean of the Root: the back face, a Human Druid with its own gain-life trigger.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        YOU_GAIN_LIFE,
        pay_for_counters_and_trample,
        "Whenever you gain life, you may pay {1}. If you do, put a +1/+1 counter on each creature you control and those creatures gain trample until end of turn.",
    )],
    ..oracle::LISETTE_DEAN_OF_THE_ROOT
};

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        opponents_nontoken_creature_would_die,
        exile_instead_apply,
        "exiles a nontoken creature an opponent controls instead of letting it die",
    )
    .then(exiled_this_way)],
    delayed: &[delayed_trigger(
        pay_for_a_pest,
        "When you do, you may pay {2}. If you do, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\"",
    )],
    back: Some(&BACK),
    ..oracle::VALENTIN_DEAN_OF_THE_VEIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::PEST];
