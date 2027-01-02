use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, tokens};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with deathtouch deals damage to a player or planeswalker" (CR 603.2, 120.3): any damage, combat
/// or not, one trigger for each player or planeswalker it is dealt to, by a creature permanent, or one as it last existed (CR 109.2,
/// 608.2h). The creature is the trigger's subject.
fn your_deathtouch_creature_deals_damage_to_player_or_planeswalker(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: dealer, target, amount, .. } = event else { return None };
    let hurt = match target {
        Target::Player(_) => true,
        Target::Object(id) => q.chars(*id).is(CardType::Planeswalker),
        _ => false,
    };
    let yours = q.controller(*dealer) == me.controller
        && prevention::is_a_creature_as_a_source(q, *dealer)
        && q.chars(*dealer).has(Keyword::Deathtouch);
    if hurt && yours && *amount > 0 { Fired::about(Target::Object(*dealer)) } else { None }
}

/// "Whenever this token deals damage to a planeswalker" (CR 603.2): the planeswalker is the trigger's subject.
fn this_deals_damage_to_a_planeswalker(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Object(hurt), amount, .. }
            if *source == me.source && *amount > 0 && q.chars(*hurt).is(CardType::Planeswalker) =>
        {
            Fired::about(Target::Object(*hurt))
        }
        _ => None,
    }
}

/// The 1/1 black Assassin creature token with deathtouch and its own ability (CR 111.1, 111.4). No other card makes it yet.
pub static ASSASSIN_OF_PLANESWALKERS: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Deathtouch]),
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, this_deals_damage_to_a_planeswalker),
        effects::destroy_subject,
        "Whenever this token deals damage to a planeswalker, destroy that planeswalker.",
    )],
    text: "Deathtouch\nWhenever this token deals damage to a planeswalker, destroy that planeswalker.",
    ..token!(Assassin)
};

fn create_an_assassin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ASSASSIN_OF_PLANESWALKERS, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, your_deathtouch_creature_deals_damage_to_player_or_planeswalker),
            effects::plus_one_counter_on_that_permanent,
            "Whenever a creature you control with deathtouch deals damage to a player or planeswalker, put a +1/+1 counter on that creature.",
        ),
        ability(
            loyalty(-2),
            create_an_assassin,
            "\u{2212}2: Create a 1/1 black Assassin creature token with deathtouch and \"Whenever this token deals damage to a planeswalker, destroy that planeswalker.\"",
        ),
    ],
    ..oracle::VRASKA_SWARMS_EMINENCE
};

pub static EXTRA: &[&CardDef] = &[&ASSASSIN_OF_PLANESWALKERS];
