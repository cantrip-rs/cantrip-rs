use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Jerren enters or another nontoken Human you control dies" (CR 603.6a, 603.10a, 111.7): the Human as it last was on the
/// battlefield, Human read through the words of this text (CR 612.2).
fn enters_or_another_nontoken_human_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let human = lands::word(q, me.source, lands::sub(Subtype::Human));
    if let Some(fired) = triggers::this_enters(q, me.source, event) {
        return Some(fired);
    }
    let old = triggers::dying(q, me.source, triggers::Which::Another, event, |q, old| !q.obj(old).token && q.chars(old).has_subtype(human))?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "You lose 1 life and create a 1/1 white Human creature token." (CR 119.3, 111.1).
fn lose_1_life_and_create_a_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    tokens::create_humans::<1>(g, item)
}

/// "If you have exactly 13 life" (CR 603.4).
fn you_have_exactly_13_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life == 13
}

fn may_pay_to_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_transform(g, item, mana("{4}{B}{B}"))
}

pub static BACK: CardDef = CardDef {
    abilities: &[ability(sacrifice(1, targets::filters::another_creature), |g, item| effects::draw(g, item, 1), "Sacrifice another creature: Draw a card.")],
    ..oracle::ORMENDAHL_THE_CORRUPTER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, enters_or_another_nontoken_human_dies),
            lose_1_life_and_create_a_human,
            "Whenever Jerren enters or another nontoken Human you control dies, you lose 1 life and create a 1/1 white Human creature token.",
        ),
        ability(
            cost("{2}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>,
            "{2}: Target Human you control gains lifelink until end of turn.",
        )
        .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Human) }>)]),
        triggered(
            triggers::YOUR_END_STEP,
            may_pay_to_transform,
            "At the beginning of your end step, if you have exactly 13 life, you may pay {4}{B}{B}. If you do, transform Jerren.",
        )
        .condition(you_have_exactly_13_life),
    ],
    back: Some(&BACK),
    ..oracle::JERREN_CORRUPTED_BISHOP
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
