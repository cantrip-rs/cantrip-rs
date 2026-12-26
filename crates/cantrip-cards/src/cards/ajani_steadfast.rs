use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, pump, targets, tokens};
use cantrip_oracle as oracle;

/// "Until end of turn, up to one target creature gets +1/+1 and gains first strike, vigilance, and lifelink." (CR 611.2a): one
/// instruction; nothing without a legal target.
fn bless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        pump(g, item.object, creature, 1, 1);
        let gained = Keywords::of(&[Keyword::FirstStrike, Keyword::Vigilance, Keyword::Lifelink]);
        g.add_effect(item.object, creature, EffectKind::AddKeywords(gained), Duration::EndOfTurn);
    });
    Ok(())
}

/// "If a source would deal damage to you or a planeswalker you control" (CR 615.1, 114.4): damage of any kind from any source to
/// the emblem's owner or to a planeswalker they control. Damage to their other permanents is not prevented.
fn to_you_or_your_planeswalker(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    match d.target {
        Target::Player(player) => player == asker.controller,
        Target::Object(id) => q.is_on_battlefield(id) && q.controller(id) == asker.controller && q.chars(id).is(CardType::Planeswalker),
        _ => false,
    }
}

pub static EMBLEM: CardDef = CardDef {
    name: "Ajani Steadfast emblem",
    has_cost: false,
    preventions: &[PreventionDef {
        hint: "prevents all but 1 of the damage to you or a planeswalker you control",
        applies: to_you_or_your_planeswalker,
        amount: PreventionAmount::Relative(prevention::all_but_one),
        then: None,
    }],
    text: "If a source would deal damage to you or a planeswalker you control, prevent all but 1 of that damage.",
    ..CardDef::BLANK
};

/// "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), bless, "+1: Until end of turn, up to one target creature gets +1/+1 and gains first strike, vigilance, and lifelink.")
            .targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(-2),
            effects::counters_on_your_creatures_and_other_planeswalkers::<1>,
            "\u{2212}2: Put a +1/+1 counter on each creature you control and a loyalty counter on each other planeswalker you control.",
        ),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"If a source would deal damage to you or a planeswalker you control, prevent all but 1 of that damage.\"",
        ),
    ],
    ..oracle::AJANI_STEADFAST
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
