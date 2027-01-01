use cantrip_api::*;
use cantrip_mechanics::{hand, lands, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

const ILLUSION: u16 = lands::sub(Subtype::Illusion);

/// The 1/1 blue Illusion creature token with "This token gets +1/+0 for each other Illusion you control" (CR 111.1, 111.4, 613.4c).
static ILLUSION_TOKEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_per_other_subtype_you_control::<ILLUSION, 1, 0>,
        "This token gets +1/+0 for each other Illusion you control.",
    )],
    text: "This token gets +1/+0 for each other Illusion you control.",
    ..token!(Illusion)
};

fn create_an_illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ILLUSION_TOKEN, 1)?;
    Ok(())
}

/// "Whenever an Illusion you control dies" (CR 700.4, 603.10a), about the permanent that died: "that creature's power" is read of it.
fn an_illusion_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::of_subtype_you_control_dies::<ILLUSION>(q, me, event)?;
    let Event::ZoneChange { old, .. } = event else { return None };
    Fired::about(Target::Object(*old))
}

/// "You may put a permanent card with mana value less than or equal to that creature's power from your hand onto the battlefield" (CR
/// 608.2d, 608.2h, 202.3): the power it last had on the battlefield (the ruling); X is 0 in a hand (CR 107.3g).
fn put_a_permanent_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(died) = item.subject.object() else { return Ok(()) };
    let power = targets::power_or_last_known(g, died);
    hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, card| {
        targets::is_permanent_card(&g.chars(card)) && i64::from(g.mana_value(card)) <= i64::from(power)
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_YOUR_SECOND_CARD,
            create_an_illusion,
            "Whenever you draw your second card each turn, create a 1/1 blue Illusion creature token with \"This token gets +1/+0 for each other Illusion you control.\"",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_illusion_you_control_dies),
            put_a_permanent_card,
            "Whenever an Illusion you control dies, you may put a permanent card with mana value less than or equal to that creature's power from your hand onto the battlefield.",
        ),
    ],
    ..oracle::MINN_WILY_ILLUSIONIST
};

pub static EXTRA: &[&CardDef] = &[&ILLUSION_TOKEN];
