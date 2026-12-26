use cantrip_api::*;
use cantrip_mechanics::{damage_target, library, targets, tokens, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "+1: Add {R}. Chandra deals 1 damage to up to one target player or planeswalker."
fn mana_and_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 1);
    damage_target(g, item, 0, 1);
    Ok(())
}

/// "+1: Exile the top card of your library. If it's red, you may cast it this turn." The card in exile is judged as the ability
/// resolves, whichever of its faces is cast later. Casting costs what it costs and keeps its timing (CR 601.3), and a land isn't cast.
fn exile_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let red = g.words(item.object).color(Color::Red);
    let top = top_of_library(g, you, 1);
    for card in g.exile_all(&top) {
        if g.obj(card).zone.is(ZoneKind::Exile) && g.chars(card).colors.has(red) {
            g.allow_play(card, you, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

/// "−7: Exile the top five cards of your library. You may cast red spells from among them this turn. You get an emblem ..." The
/// spell a card would be cast as is judged, not the card (CR 601.3e): a red Adventure of a card that isn't red may be cast.
fn exile_five_and_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let red = g.words(item.object).color(Color::Red);
    library::exile_top_may_play(g, you, 5, you, PlayGrant { expiry: Expiry::EndOfTurn, spells: SpellsAllowed::OfColor(red), ..PlayGrant::CAST });
    tokens::create_emblem(g, you, &EMBLEM);
    Ok(())
}

/// "Whenever you cast a red spell", the spell riding along as "that spell".
fn cast_a_red_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } => triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>(q, me, event).and(Fired::about(Target::Object(*spell))),
        _ => None,
    }
}

/// "X is the amount of mana spent to cast that spell": the mana really paid (CR 601.2h), 0 for a spell cast without paying, and known
/// of a spell that has left the stack.
fn damage_for_mana_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let spent = g.obj(spell).spent.total();
    damage_target(g, item, 0, spent);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Chandra, Dressed to Kill emblem",
    has_cost: false,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, cast_a_red_spell),
        damage_for_mana_spent,
        "Whenever you cast a red spell, this emblem deals X damage to any target, where X is the amount of mana spent to cast that spell.",
    )
    .targets(&[targets::ANY])],
    text: "Whenever you cast a red spell, this emblem deals X damage to any target, where X is the amount of mana spent to cast that spell.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), mana_and_damage, "+1: Add {R}. Chandra deals 1 damage to up to one target player or planeswalker.")
            .targets(&[targets::PLAYER_OR_PLANESWALKER.optional()])
            .produces_mana(),
        ability(loyalty(1), exile_top_card, "+1: Exile the top card of your library. If it's red, you may cast it this turn."),
        ability(
            loyalty(-7),
            exile_five_and_emblem,
            "\u{2212}7: Exile the top five cards of your library. You may cast red spells from among them this turn. You get an emblem with \"Whenever you cast a red spell, this emblem deals X damage to any target, where X is the amount of mana spent to cast that spell.\"",
        ),
    ],
    ..oracle::CHANDRA_DRESSED_TO_KILL
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
