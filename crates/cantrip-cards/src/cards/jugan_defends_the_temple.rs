use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, modified, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new(
    "PutPlusOneCounters",
    "pay {X}?",
    "When you do, put X +1/+1 counters on the creature that entered",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "Whenever another creature you control enters, you may pay {X}. When you do, ..." (CR 107.3f, 603.12): "that creature" is the one
/// that entered, which the reflexive ability is about too.
fn may_pay_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_x_then_when_you_do(g, item, &BACK, &PAY_X, item.subject)
}

/// "Put X +1/+1 counters on that creature" (CR 122.1): the X that was paid; a creature that has left the battlefield is a new object
/// (CR 400.7) and gets none.
fn x_counters_on_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object().filter(|&c| targets::permanent(g, c)) {
        g.add_counters(creature, CounterKind::PlusOne, item.x as i32);
    }
    Ok(())
}

/// "As long as you control five or more modified creatures, this creature ..." (CR 700.9, 604.1): this creature among them if it is
/// modified itself, counted again on every pass.
fn itself_while_you_control_five_modified(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && {
        let you = q.controller(source);
        let modified = q.state().battlefield().iter().filter(|&&id| {
            q.controller(id) == you && q.chars(id).is(CardType::Creature) && modified::is_modified_in_layers(q, id)
        });
        modified.count() >= 5
    }
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        may_pay_x,
        "Whenever another creature you control enters, you may pay {X}. When you do, put X +1/+1 counters on that creature.",
    )],
    statics: &[
        static_ability(
            Layer::Ability,
            itself_while_you_control_five_modified,
            statics::have_trample,
            "As long as you control five or more modified creatures, this creature gets +5/+5 and has trample. (Equipment, Auras you control, and counters are modifications.)",
        ),
        static_ability(
            Layer::PtModify,
            itself_while_you_control_five_modified,
            statics::plus_pt::<5, 5>,
            "As long as you control five or more modified creatures, this creature gets +5/+5 and has trample. (Equipment, Auras you control, and counters are modifications.)",
        )
        .continues(),
    ],
    delayed: &[delayed_trigger(x_counters_on_that_creature, "When you do, put X +1/+1 counters on that creature.")],
    ..oracle::REMNANT_OF_THE_RISING_STAR
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, tokens::create_a_human_monk, "I \u{2014} Create a 1/1 green Human Monk creature token with \"{T}: Add {G}.\""),
        chapter(2, effects::plus_one_counter_on_each_target, "II \u{2014} Put a +1/+1 counter on each of up to two target creatures.")
            .targets(&[targets::CREATURE.between(0, 2)]),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::JUGAN_DEFENDS_THE_TEMPLE
};
pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_MONK];
