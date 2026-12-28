use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_transformed, exile_and_return_under, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever a source an opponent controls deals damage to you or a permanent you control": the damage is dealt by a source the
/// opponent controls, to the trigger's controller or a permanent they control (CR 120.2, 603.2). The source is the
/// subject (`Target::Object`) for "that source's controller".
fn opponent_source_deals_damage_to_you_or_your_permanent(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::Damage { source: dealer, target, .. } = event else { return None };
    let you = q.controller(source);
    let hits_you = match target {
        Target::Player(player) => *player == you,
        Target::Object(hurt) => q.controller(*hurt) == you,
        _ => false,
    };
    if hits_you && q.controller(*dealer) != you { Fired::about(Target::Object(*dealer)) } else { None }
}

/// "... that source's controller loses 2 life unless they pay {1}" (CR 603.2, 118.12): the source's controller as this
/// resolves, or as it last existed if it is gone (CR 608.2h), is asked to pay {1}; if they do not, they lose 2 life.
fn pay_one_or_lose_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static PAY_OR_LOSE: Question = Question::new("Pay", "pay {1}, or lose 2 life?", "", "Pay {1}", "Lose 2 life").no_default();
    let Some(dealer) = item.subject.object() else { return Ok(()) };
    let player = g.controller(dealer);
    let cost = Cost { mana: generic(1), ..Cost::NONE };
    if !g.may_pay(g.item_asker(item, player), item.object, cost, &PAY_OR_LOSE)? {
        g.lose_life(player, 2);
    }
    Ok(())
}

/// Sorcery speed: "Exile Elesh Norn, then return it to the battlefield transformed under its owner's control" (CR 712.11a). The
/// owner is read before the exile, as the object changes zones.
fn exile_and_return_transformed_under_owner(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owner = g.obj(item.object).owner;
    exile_and_return_transformed(g, item.object, owner)
}

/// I: "Incubate 2 five times, then transform all Incubator tokens you control." Each incubation is its own; then every Incubator
/// the controller has, the five new ones among them, transforms (CR 701.53, 701.27a).
fn chapter_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..5 {
        tokens::incubate(g, item.controller, 2)?;
    }
    tokens::transform_all_incubators_you_control(g, item)
}

/// III: "Destroy all other permanents except for artifacts, lands, and Phyrexians." The Saga itself is not destroyed (it is not
/// "other"); then "Exile this Saga, then return it to the battlefield (front face up)" (CR 712.11), under
/// the control of whoever controls this ability, for it names nobody else (CR 110.2a).
fn chapter_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let phyrexian = g.words(item.object).subtype(Subtype::Phyrexian);
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != item.object && !g.chars(id).is(CardType::Artifact) && !g.chars(id).is(CardType::Land) && !g.chars(id).has_subtype(phyrexian))
        .collect();
    g.destroy_all(&doomed);
    g.end_sentence();
    exile_and_return_under(g, item.object, item.controller)
}

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];

pub static BACK: CardDef = CardDef {
    abilities: &[
        chapter(1, chapter_one, "I \u{2014} Incubate 2 five times, then transform all Incubator tokens you control."),
        chapter(2, effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::DoubleStrike]).0 }>, "II \u{2014} Creatures you control get +1/+1 and gain double strike until end of turn."),
        chapter(3, chapter_three, "III \u{2014} Destroy all other permanents except for artifacts, lands, and Phyrexians. Exile this Saga, then return it to the battlefield (front face up)."),
    ],
    ..oracle::THE_ARGENT_ETCHINGS
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, opponent_source_deals_damage_to_you_or_your_permanent),
            pay_one_or_lose_two,
            "Whenever a source an opponent controls deals damage to you or a permanent you control, that source's controller loses 2 life unless they pay {1}.",
        ),
        ability(
            cost("{2}{W}").and(sacrifice(3, targets::filters::another_creature)),
            exile_and_return_transformed_under_owner,
            "{2}{W}, Sacrifice three other creatures: Exile Elesh Norn, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::ELESH_NORN
};
